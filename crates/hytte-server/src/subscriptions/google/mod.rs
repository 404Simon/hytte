mod client;
mod resource;
mod sync;

use std::collections::BTreeSet;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool};
use url::Url;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use self::client::{AccountId, GoogleError, ListedCalendar};
pub use self::client::{Endpoints, Google};
pub use self::sync::{events_of as events, sync};
use super::{create, show_in_personal_project};
use crate::app::AppState;
use crate::auth::session::{AdminSession, Session};
use crate::auth::token::{self, Token};
use crate::calendars::{Access, Color, SubscriptionId, remind_by_default};
use crate::changes::Live;
use crate::db::begin_write;
use crate::error::ApiError;
use crate::projects::ProjectId;
use crate::reminders::Reminders;
use crate::users::{Email, Name, UserId};

const APP_PREFIX: &str = "app.";
const DEFAULT_COLOR: &str = "#4285f4";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(show))
        .routes(routes!(start_login))
        .routes(routes!(connect))
        .routes(routes!(disconnect))
        .routes(routes!(calendars, subscribe))
        .routes(routes!(show_client, replace_client))
}

impl From<GoogleError> for ApiError {
    fn from(error: GoogleError) -> Self {
        match error {
            GoogleError::NotConfigured => Self::GoogleDisabled,
            GoogleError::Expired | GoogleError::MissingAccess => Self::Forbidden,
            GoogleError::Rejected { .. } | GoogleError::Unavailable(_) => {
                Self::GoogleFailed(error.into())
            }
        }
    }
}

#[derive(Serialize, ToSchema)]
struct GoogleOverview {
    configured: bool,
    accounts: Vec<GoogleAccount>,
}

#[derive(Serialize, ToSchema)]
struct GoogleAccount {
    id: AccountId,
    email: Email,
    expired: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct StartLogin {
    #[schema(value_type = String)]
    redirect_uri: Url,
    #[serde(default)]
    from_app: bool,
}

#[derive(Serialize, ToSchema)]
struct StartedLogin {
    #[schema(value_type = String)]
    url: Url,
}

#[derive(Deserialize, ToSchema)]
struct FinishLogin {
    state: String,
    code: String,
}

#[derive(Serialize, ToSchema)]
struct ConnectedAccount {
    id: AccountId,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct GoogleCalendar {
    id: String,
    name: Name,
    color: Color,
    subscription_id: Option<SubscriptionId>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct AddCalendar {
    calendar_id: String,
}

#[derive(Serialize, ToSchema)]
struct AddedCalendar {
    id: SubscriptionId,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ShownClient {
    client_id: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct GoogleClient {
    client_id: String,
    client_secret: String,
}

#[utoipa::path(get, path = "/google", responses((status = 200, body = GoogleOverview)))]
async fn show(
    session: Session,
    State(db): State<SqlitePool>,
) -> Result<Json<GoogleOverview>, ApiError> {
    let configured =
        sqlx::query_scalar!(r#"SELECT EXISTS(SELECT 1 FROM google_client) AS "configured: bool""#)
            .fetch_one(&db)
            .await?;
    let accounts = sqlx::query_as!(
        GoogleAccount,
        r#"SELECT id AS "id: AccountId", email AS "email: Email", expired AS "expired: bool"
           FROM google_accounts WHERE user_id = ? ORDER BY email"#,
        session.user.id
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(GoogleOverview {
        configured,
        accounts,
    }))
}

#[utoipa::path(
    post,
    path = "/google/login",
    request_body = StartLogin,
    responses((status = 200, body = StartedLogin)),
)]
async fn start_login(
    session: Session,
    State(db): State<SqlitePool>,
    State(google): State<Google>,
    Json(StartLogin {
        redirect_uri,
        from_app,
    }): Json<StartLogin>,
) -> Result<Json<StartedLogin>, ApiError> {
    let mut state = Token::generate().map_err(anyhow::Error::from)?.secret;
    if from_app {
        state.insert_str(0, APP_PREFIX);
    }
    let state_hash = token::hash(&state);
    let verifier = Token::generate().map_err(anyhow::Error::from)?.secret;
    let redirect_uri = redirect_uri.as_str();
    let url = google.login_url(redirect_uri, &state, &verifier).await?;
    let mut tx = begin_write(&db).await?;
    sqlx::query!("DELETE FROM google_logins WHERE expires_at <= unixepoch()")
        .execute(&mut *tx)
        .await?;
    sqlx::query!(
        "INSERT INTO google_logins (state_hash, user_id, redirect_uri, verifier, expires_at)
         VALUES (?, ?, ?, ?, unixepoch('now', '+1 hour'))",
        state_hash,
        session.user.id,
        redirect_uri,
        verifier
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(StartedLogin { url }))
}

#[utoipa::path(
    post,
    path = "/google/accounts",
    request_body = FinishLogin,
    responses((status = 200, body = ConnectedAccount)),
)]
async fn connect(
    session: Session,
    State(db): State<SqlitePool>,
    State(google): State<Google>,
    Json(FinishLogin { state, code }): Json<FinishLogin>,
) -> Result<Json<ConnectedAccount>, ApiError> {
    let state_hash = token::hash(&state);
    let started = sqlx::query!(
        "DELETE FROM google_logins WHERE state_hash = ? AND user_id = ? AND expires_at > unixepoch()
         RETURNING redirect_uri, verifier",
        state_hash,
        session.user.id
    )
    .fetch_optional(&db)
    .await?
    .ok_or(ApiError::NotFound)?;
    let login = google
        .log_in(&code, &started.redirect_uri, &started.verifier)
        .await?;
    let refresh_token = google.secrets.seal(&login.refresh_token)?;
    let id = AccountId(Uuid::now_v7());
    let id = sqlx::query_scalar!(
        r#"INSERT INTO google_accounts (id, user_id, google_id, email, refresh_token)
           VALUES (?, ?, ?, ?, ?)
           ON CONFLICT (user_id, google_id) DO UPDATE
             SET email = excluded.email, refresh_token = excluded.refresh_token, expired = 0
           RETURNING id AS "id: AccountId""#,
        id,
        session.user.id,
        login.google_id,
        login.email,
        refresh_token
    )
    .fetch_one(&db)
    .await?;
    google.forget(id).await;
    Ok(Json(ConnectedAccount { id }))
}

#[utoipa::path(delete, path = "/google/accounts/{id}", responses((status = 204)))]
async fn disconnect(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    State(google): State<Google>,
    Path(id): Path<AccountId>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    let project_ids = sqlx::query_scalar!(
        r#"SELECT project_id AS "project_id: ProjectId"
           FROM calendars JOIN google_calendars USING (subscription_id)
           JOIN google_accounts ON google_accounts.id = account_id
           WHERE account_id = ? AND user_id = ?"#,
        id,
        session.user.id
    )
    .fetch_all(&mut *tx)
    .await?;
    sqlx::query!(
        "DELETE FROM subscriptions WHERE user_id = ?
           AND id IN (SELECT subscription_id FROM google_calendars WHERE account_id = ?)",
        session.user.id,
        id
    )
    .execute(&mut *tx)
    .await?;
    let refresh_token = sqlx::query_scalar!(
        "DELETE FROM google_accounts WHERE id = ? AND user_id = ? RETURNING refresh_token",
        id,
        session.user.id
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    tx.commit().await?;
    google.forget(id).await;
    for project_id in project_ids {
        live.project_changed(project_id);
    }
    let refresh_token = google.secrets.unseal(&refresh_token)?;
    if let Err(error) = google.revoke(&refresh_token).await {
        tracing::warn!("revoke a Google login: {error}");
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/google/accounts/{id}/calendars",
    responses((status = 200, body = Vec<GoogleCalendar>)),
)]
async fn calendars(
    session: Session,
    State(db): State<SqlitePool>,
    State(google): State<Google>,
    Path(id): Path<AccountId>,
) -> Result<Json<Vec<GoogleCalendar>>, ApiError> {
    require_account(&db, id, session.user.id).await?;
    let mut calendars = Vec::new();
    for listed in google.calendars(id).await? {
        let subscription_id = sqlx::query_scalar!(
            r#"SELECT subscription_id AS "id: SubscriptionId" FROM google_calendars
               WHERE account_id = ? AND calendar_id = ?"#,
            id,
            listed.id
        )
        .fetch_optional(&db)
        .await?;
        calendars.push(GoogleCalendar {
            name: listed.name()?,
            color: listed.color()?,
            id: listed.id,
            subscription_id,
        });
    }
    Ok(Json(calendars))
}

#[utoipa::path(
    post,
    path = "/google/accounts/{id}/calendars",
    request_body = AddCalendar,
    responses((status = 200, body = AddedCalendar)),
)]
async fn subscribe(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    State(google): State<Google>,
    Path(account_id): Path<AccountId>,
    Json(AddCalendar { calendar_id }): Json<AddCalendar>,
) -> Result<Json<AddedCalendar>, ApiError> {
    require_account(&db, account_id, session.user.id).await?;
    let (listed, loaded) = tokio::try_join!(
        google.calendars(account_id),
        google.changes(account_id, &calendar_id, None)
    )?;
    let listed = listed
        .into_iter()
        .find(|calendar| calendar.id == calendar_id)
        .ok_or(ApiError::NotFound)?;
    let mut tx = begin_write(&db).await?;
    require_account(&mut *tx, account_id, session.user.id).await?;
    let id = create(&mut tx, &session.user, &listed.name()?, &listed.color()?).await?;
    let added = sqlx::query!(
        "INSERT INTO google_calendars
           (subscription_id, account_id, calendar_id, editable, zone, sync_token)
         VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT DO NOTHING",
        id,
        account_id,
        calendar_id,
        loaded.editable,
        loaded.zone,
        loaded.sync_token
    )
    .execute(&mut *tx)
    .await?;
    if added.rows_affected() == 0 {
        return Err(ApiError::Conflict);
    }
    for resource in &loaded.events {
        sync::store(&mut tx, id, resource).await?;
    }
    let events = events(&mut tx, id).await?;
    let access = if loaded.editable {
        Access::Edit
    } else {
        Access::Details
    };
    let changes = show_in_personal_project(&mut tx, id, &session.user, access, &events).await?;
    remind_by_default(&mut tx, id, session.user.id, listed.reminders()?).await?;
    live.commit(tx, &changes).await?;
    Ok(Json(AddedCalendar { id }))
}

#[utoipa::path(get, path = "/admin/google", responses((status = 200, body = ShownClient)))]
async fn show_client(
    _: AdminSession,
    State(db): State<SqlitePool>,
) -> Result<Json<ShownClient>, ApiError> {
    let client_id = sqlx::query_scalar!("SELECT client_id FROM google_client")
        .fetch_optional(&db)
        .await?;
    Ok(Json(ShownClient { client_id }))
}

#[utoipa::path(
    put,
    path = "/admin/google",
    request_body = GoogleClient,
    responses((status = 204)),
)]
async fn replace_client(
    _: AdminSession,
    State(db): State<SqlitePool>,
    State(google): State<Google>,
    Json(client): Json<GoogleClient>,
) -> Result<StatusCode, ApiError> {
    let client_id = client.client_id.trim();
    let client_secret = google.secrets.seal(client.client_secret.trim())?;
    sqlx::query!(
        "INSERT OR REPLACE INTO google_client (id, client_id, client_secret) VALUES (1, ?, ?)",
        client_id,
        client_secret
    )
    .execute(&db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

impl ListedCalendar {
    fn name(&self) -> anyhow::Result<Name> {
        let title = self.summary_override.as_ref().unwrap_or(&self.summary);
        [title, &self.id]
            .into_iter()
            .find_map(|text| Name::shortened(text).ok())
            .ok_or_else(|| anyhow::anyhow!("a Google calendar has no name"))
    }

    fn color(&self) -> anyhow::Result<Color> {
        let color = self.background_color.as_deref().unwrap_or(DEFAULT_COLOR);
        Ok(color.parse().or_else(|_| DEFAULT_COLOR.parse())?)
    }

    fn reminders(&self) -> anyhow::Result<Reminders> {
        let minutes: BTreeSet<_> = self
            .default_reminders
            .iter()
            .filter(|reminder| reminder.method == "popup")
            .map(|reminder| reminder.minutes)
            .collect();
        Ok(minutes.try_into()?)
    }
}

pub async fn is_editable(db: &mut SqliteConnection, id: SubscriptionId) -> sqlx::Result<bool> {
    let editable = sqlx::query_scalar!(
        r#"SELECT editable AS "editable: bool" FROM google_calendars WHERE subscription_id = ?"#,
        id
    )
    .fetch_optional(db)
    .await?;
    Ok(editable.unwrap_or(false))
}

async fn require_account(
    db: impl sqlx::SqliteExecutor<'_>,
    id: AccountId,
    user_id: UserId,
) -> Result<(), ApiError> {
    sqlx::query_scalar!(
        "SELECT 1 FROM google_accounts WHERE id = ? AND user_id = ?",
        id,
        user_id
    )
    .fetch_optional(db)
    .await?
    .map(|_| ())
    .ok_or(ApiError::NotFound)
}
