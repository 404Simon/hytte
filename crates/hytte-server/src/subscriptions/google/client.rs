use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use reqwest::{Client, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use tokio::sync::Mutex;
use url::Url;
use utoipa::ToSchema;
use uuid::Uuid;

use super::resource::Resource;
use crate::monitoring;
use crate::secrets::Secrets;
use crate::users::Email;

const TIMEOUT: Duration = Duration::from_secs(20);
const SPARE_TIME: Duration = Duration::from_mins(1);
const LIST_SCOPE: &str = "https://www.googleapis.com/auth/calendar.calendarlist.readonly";
const EVENTS_SCOPE: &str = "https://www.googleapis.com/auth/calendar.events";
const LIMIT_REASONS: [&str; 4] = [
    "rateLimitExceeded",
    "userRateLimitExceeded",
    "quotaExceeded",
    "accessNotConfigured",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct AccountId(pub Uuid);

#[derive(Clone)]
pub struct Endpoints {
    login: Url,
    token: Url,
    revoke: Url,
    calendar: Url,
}

impl Default for Endpoints {
    fn default() -> Self {
        let url = |text: &str| text.parse().expect("the address is valid");
        Self {
            login: url("https://accounts.google.com/o/oauth2/v2/auth"),
            token: url("https://oauth2.googleapis.com/token"),
            revoke: url("https://oauth2.googleapis.com/revoke"),
            calendar: url("https://www.googleapis.com/calendar/v3"),
        }
    }
}

impl FromStr for Endpoints {
    type Err = url::ParseError;

    fn from_str(server: &str) -> Result<Self, Self::Err> {
        let server: Url = server.parse()?;
        Ok(Self {
            login: server.join("/login")?,
            token: server.join("/token")?,
            revoke: server.join("/revoke")?,
            calendar: server.join("/calendar")?,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GoogleError {
    #[error("the server has no Google client")]
    NotConfigured,
    #[error("the Google login has expired")]
    Expired,
    #[error("Google access to the calendars was not granted")]
    MissingAccess,
    #[error("Google refused the request with {status}: {reason}")]
    Rejected { status: StatusCode, reason: String },
    #[error(transparent)]
    Unavailable(#[from] anyhow::Error),
}

impl From<reqwest::Error> for GoogleError {
    fn from(error: reqwest::Error) -> Self {
        Self::Unavailable(error.without_url().into())
    }
}

impl From<sqlx::Error> for GoogleError {
    fn from(error: sqlx::Error) -> Self {
        Self::Unavailable(error.into())
    }
}

struct AccessToken {
    token: String,
    valid_until: Instant,
}

struct ClientDetails {
    id: String,
    secret: String,
}

#[derive(Clone)]
pub struct Google {
    http: Client,
    endpoints: Arc<Endpoints>,
    db: SqlitePool,
    pub secrets: Secrets,
    tokens: Arc<Mutex<HashMap<AccountId, AccessToken>>>,
}

pub struct Login {
    pub google_id: String,
    pub email: Email,
    pub refresh_token: String,
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
    id_token: Option<String>,
    #[serde(default)]
    scope: String,
}

#[derive(Deserialize)]
struct Identity {
    sub: String,
    email: Email,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page<T> {
    #[serde(default = "Vec::new")]
    items: Vec<T>,
    next_page_token: Option<String>,
    next_sync_token: Option<String>,
    time_zone: Option<String>,
    access_role: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListedCalendar {
    pub id: String,
    #[serde(default)]
    pub summary: String,
    pub summary_override: Option<String>,
    pub background_color: Option<String>,
    #[serde(default)]
    pub default_reminders: Vec<ListedReminder>,
}

#[derive(Deserialize)]
pub struct ListedReminder {
    pub method: String,
    pub minutes: i32,
}

pub struct Changes {
    pub events: Vec<Resource>,
    pub sync_token: String,
    pub zone: String,
    pub editable: bool,
}

impl Google {
    pub fn new(endpoints: Endpoints, db: SqlitePool, secrets: Secrets) -> reqwest::Result<Self> {
        Ok(Self {
            http: Client::builder().timeout(TIMEOUT).build()?,
            endpoints: Arc::new(endpoints),
            db,
            secrets,
            tokens: Arc::default(),
        })
    }

    pub async fn login_url(
        &self,
        redirect_uri: &str,
        state: &str,
        verifier: &str,
    ) -> Result<Url, GoogleError> {
        let client = self.client().await?;
        let mut url = self.endpoints.login.clone();
        url.query_pairs_mut().extend_pairs([
            ("client_id", client.id.as_str()),
            ("redirect_uri", redirect_uri),
            ("response_type", "code"),
            (
                "scope",
                &format!("openid email {LIST_SCOPE} {EVENTS_SCOPE}"),
            ),
            ("access_type", "offline"),
            ("prompt", "consent select_account"),
            ("state", state),
            (
                "code_challenge",
                &URL_SAFE_NO_PAD.encode(Sha256::digest(verifier)),
            ),
            ("code_challenge_method", "S256"),
        ]);
        Ok(url)
    }

    pub async fn log_in(
        &self,
        code: &str,
        redirect_uri: &str,
        verifier: &str,
    ) -> Result<Login, GoogleError> {
        let tokens = self
            .request_tokens(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", redirect_uri),
                ("code_verifier", verifier),
            ])
            .await?;
        let granted: Vec<_> = tokens.scope.split(' ').collect();
        if ![LIST_SCOPE, EVENTS_SCOPE]
            .iter()
            .all(|scope| granted.contains(scope))
        {
            return Err(GoogleError::MissingAccess);
        }
        let identity = tokens.id_token.context("Google sent no identity")?;
        let identity = identity
            .split('.')
            .nth(1)
            .context("the identity is not a token")?;
        let identity = URL_SAFE_NO_PAD
            .decode(identity)
            .context("decode the identity")?;
        let Identity { sub, email } =
            serde_json::from_slice(&identity).context("read the identity")?;
        Ok(Login {
            google_id: sub,
            email,
            refresh_token: tokens
                .refresh_token
                .context("Google sent no refresh token")?,
        })
    }

    pub async fn revoke(&self, refresh_token: &str) -> Result<(), GoogleError> {
        self.http
            .post(self.endpoints.revoke.clone())
            .form(&[("token", refresh_token)])
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    pub async fn forget(&self, account_id: AccountId) {
        self.tokens.lock().await.remove(&account_id);
    }

    pub async fn calendars(
        &self,
        account_id: AccountId,
    ) -> Result<Vec<ListedCalendar>, GoogleError> {
        let url = self.url(&["users", "me", "calendarList"]);
        let query = [("minAccessRole", "reader"), ("maxResults", "250")];
        Ok(self.pages(account_id, &url, &query).await?.items)
    }

    pub async fn changes(
        &self,
        account_id: AccountId,
        calendar_id: &str,
        sync_token: Option<&str>,
    ) -> Result<Changes, GoogleError> {
        let url = self.url(&["calendars", calendar_id, "events"]);
        let mut query = vec![("maxResults", "2500")];
        query.extend(sync_token.map(|token| ("syncToken", token)));
        let page = self.pages(account_id, &url, &query).await?;
        Ok(Changes {
            events: page.items,
            sync_token: page.next_sync_token.context("Google sent no sync token")?,
            zone: page.time_zone.context("Google sent no time zone")?,
            editable: matches!(
                page.access_role.as_deref(),
                Some("owner" | "writer" | "writerWithoutPrivateAccess")
            ),
        })
    }

    pub async fn send(
        &self,
        account_id: AccountId,
        method: Method,
        path: &[&str],
        body: Option<&Value>,
    ) -> Result<Vec<u8>, GoogleError> {
        let mut url = self.url(path);
        url.query_pairs_mut().extend_pairs([
            ("sendUpdates", "all"),
            ("conferenceDataVersion", "1"),
            ("supportsAttachments", "true"),
        ]);
        monitoring::request("google", self.request(account_id, method, url, body)).await
    }

    pub async fn move_event(
        &self,
        account_id: AccountId,
        calendar_id: &str,
        event_id: &str,
        destination: &str,
    ) -> Result<(), GoogleError> {
        let mut url = self.url(&["calendars", calendar_id, "events", event_id, "move"]);
        url.query_pairs_mut()
            .extend_pairs([("destination", destination), ("sendUpdates", "all")]);
        let moved = self.request(account_id, Method::POST, url, None);
        monitoring::request("google", moved).await?;
        Ok(())
    }

    pub async fn instance(
        &self,
        account_id: AccountId,
        calendar_id: &str,
        event_id: &str,
        original_start: &str,
    ) -> Result<String, GoogleError> {
        let url = self.url(&["calendars", calendar_id, "events", event_id, "instances"]);
        let query = [("originalStart", original_start), ("showDeleted", "true")];
        let page: Page<Resource> = self.pages(account_id, &url, &query).await?;
        page.items
            .into_iter()
            .next()
            .map(|instance| instance.id)
            .ok_or(GoogleError::Rejected {
                status: StatusCode::NOT_FOUND,
                reason: "the event does not take place on this date".to_owned(),
            })
    }

    fn url(&self, path: &[&str]) -> Url {
        let mut url = self.endpoints.calendar.clone();
        url.path_segments_mut()
            .expect("the address has a path")
            .extend(path);
        url
    }

    async fn pages<T: DeserializeOwned>(
        &self,
        account_id: AccountId,
        url: &Url,
        query: &[(&str, &str)],
    ) -> Result<Page<T>, GoogleError> {
        let mut items = Vec::new();
        let mut next = None;
        loop {
            let mut url = url.clone();
            url.query_pairs_mut()
                .extend_pairs(query)
                .extend_pairs(next.iter().map(|token: &String| ("pageToken", token)));
            let body = self.request(account_id, Method::GET, url, None);
            let body = monitoring::request("google", body).await?;
            let mut page: Page<T> =
                serde_json::from_slice(&body).context("read an answer from Google")?;
            items.append(&mut page.items);
            next = page.next_page_token.take();
            if next.is_none() {
                page.items = items;
                return Ok(page);
            }
        }
    }

    async fn request(
        &self,
        account_id: AccountId,
        method: Method,
        url: Url,
        body: Option<&Value>,
    ) -> Result<Vec<u8>, GoogleError> {
        let token = self.access_token(account_id).await?;
        let mut request = self.http.request(method, url).bearer_auth(token);
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request.send().await?;
        let status = response.status();
        let body = response.bytes().await?;
        if status.is_success() {
            return Ok(body.into());
        }
        let reason = refusal(&body);
        if status == StatusCode::UNAUTHORIZED {
            self.forget(account_id).await;
        }
        let temporary = status.is_server_error()
            || [StatusCode::UNAUTHORIZED, StatusCode::TOO_MANY_REQUESTS].contains(&status)
            || LIMIT_REASONS.contains(&reason.as_str());
        Err(if temporary {
            anyhow::anyhow!("Google answered with {status}: {reason}").into()
        } else {
            GoogleError::Rejected { status, reason }
        })
    }

    async fn access_token(&self, account_id: AccountId) -> Result<String, GoogleError> {
        if let Some(known) = self.tokens.lock().await.get(&account_id)
            && known.valid_until > Instant::now()
        {
            return Ok(known.token.clone());
        }
        let sealed = sqlx::query_scalar!(
            "SELECT refresh_token FROM google_accounts WHERE id = ? AND NOT expired",
            account_id
        )
        .fetch_optional(&self.db)
        .await?
        .ok_or(GoogleError::Expired)?;
        let refresh_token = self.secrets.unseal(&sealed)?;
        let tokens = self
            .request_tokens(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", &refresh_token),
            ])
            .await;
        if matches!(tokens, Err(GoogleError::Expired)) {
            sqlx::query!(
                "UPDATE google_accounts SET expired = 1 WHERE id = ? AND refresh_token = ?",
                account_id,
                sealed
            )
            .execute(&self.db)
            .await?;
        }
        let tokens = tokens?;
        let lifetime = Duration::from_secs(tokens.expires_in).saturating_sub(SPARE_TIME);
        self.tokens.lock().await.insert(
            account_id,
            AccessToken {
                token: tokens.access_token.clone(),
                valid_until: Instant::now() + lifetime,
            },
        );
        Ok(tokens.access_token)
    }

    async fn request_tokens(&self, form: &[(&str, &str)]) -> Result<Tokens, GoogleError> {
        let client = self.client().await?;
        let mut form = form.to_vec();
        form.extend([
            ("client_id", client.id.as_str()),
            ("client_secret", client.secret.as_str()),
        ]);
        let response = self
            .http
            .post(self.endpoints.token.clone())
            .form(&form)
            .send()
            .await?;
        let status = response.status();
        let body = response.bytes().await?;
        if status.is_success() {
            return Ok(serde_json::from_slice(&body).context("read the tokens from Google")?);
        }
        match refusal(&body).as_str() {
            "invalid_grant" => Err(GoogleError::Expired),
            reason => Err(anyhow::anyhow!("Google gave no token: {status} {reason}").into()),
        }
    }

    async fn client(&self) -> Result<ClientDetails, GoogleError> {
        let client = sqlx::query!("SELECT client_id, client_secret FROM google_client")
            .fetch_optional(&self.db)
            .await?
            .ok_or(GoogleError::NotConfigured)?;
        Ok(ClientDetails {
            id: client.client_id,
            secret: self.secrets.unseal(&client.client_secret)?,
        })
    }
}

fn refusal(body: &[u8]) -> String {
    let body: Value = serde_json::from_slice(body).unwrap_or_default();
    body.pointer("/error/errors/0/reason")
        .or_else(|| body.pointer("/error/status"))
        .or_else(|| body.get("error"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned()
}
