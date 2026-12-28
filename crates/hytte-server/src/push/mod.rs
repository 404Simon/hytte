mod message;
mod reminders;
mod signer;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hytte_core::Zone;
use reqwest::Method;
use reqwest::header::{AUTHORIZATION, CONTENT_ENCODING};
use serde::{Deserialize, Deserializer, Serialize};
use sqlx::SqlitePool;
use url::Url;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use self::message::{Recipient, encrypt};
pub use self::reminders::send_every_minute as send_reminders;
pub use self::signer::KEY_FILE;
use self::signer::Signer;
use crate::app::AppState;
use crate::auth::session::Session;
use crate::error::ApiError;
use crate::web_client::WebClient;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(show_key))
        .routes(routes!(register, forget))
}

#[derive(Clone)]
pub struct Push {
    web_client: WebClient,
    signer: Arc<Signer>,
}

impl Push {
    pub fn new(web_client: WebClient, data_dir: &Path) -> anyhow::Result<Self> {
        Ok(Self {
            web_client,
            signer: Arc::new(Signer::open(data_dir)?),
        })
    }

    async fn send(
        &self,
        endpoint: &Url,
        recipient: &Recipient,
        content: &[u8],
        keep: Duration,
    ) -> anyhow::Result<Delivery> {
        let response = self
            .web_client
            .request(Method::POST, endpoint.clone())?
            .header(AUTHORIZATION, self.signer.authorize(endpoint)?)
            .header(CONTENT_ENCODING, "aes128gcm")
            .header("ttl", keep.as_secs())
            .header("urgency", "high")
            .body(encrypt(content, recipient)?)
            .send()
            .await
            .map_err(reqwest::Error::without_url)?;
        if matches!(response.status(), StatusCode::NOT_FOUND | StatusCode::GONE) {
            return Ok(Delivery::DeviceGone);
        }
        response
            .error_for_status()
            .map_err(reqwest::Error::without_url)?;
        Ok(Delivery::Accepted)
    }
}

enum Delivery {
    Accepted,
    DeviceGone,
}

#[derive(Serialize, ToSchema)]
struct PushKey {
    key: String,
}

#[derive(Deserialize, ToSchema)]
struct PushDevice {
    #[schema(value_type = String)]
    endpoint: Url,
    keys: DeviceKeys,
    zone: Zone,
}

#[derive(Deserialize, ToSchema)]
struct DeviceKeys {
    #[serde(deserialize_with = "base64")]
    #[schema(value_type = String)]
    p256dh: Vec<u8>,
    #[serde(deserialize_with = "base64")]
    #[schema(value_type = String)]
    auth: Vec<u8>,
}

fn base64<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    URL_SAFE_NO_PAD
        .decode(String::deserialize(deserializer)?)
        .map_err(serde::de::Error::custom)
}

#[utoipa::path(get, path = "/push/key", responses((status = 200, body = PushKey)))]
async fn show_key(_: Session, State(push): State<Push>) -> Json<PushKey> {
    Json(PushKey {
        key: push.signer.public_key(),
    })
}

#[utoipa::path(
    put,
    path = "/push/device",
    request_body = PushDevice,
    responses((status = 204)),
)]
async fn register(
    session: Session,
    State(db): State<SqlitePool>,
    Json(PushDevice {
        endpoint,
        keys,
        zone,
    }): Json<PushDevice>,
) -> Result<StatusCode, ApiError> {
    let endpoint = endpoint.as_str();
    let zone = String::from(zone);
    sqlx::query!(
        "INSERT OR REPLACE INTO push_devices (token_hash, endpoint, public_key, secret, zone)
         VALUES (?, ?, ?, ?, ?)",
        session.token_hash,
        endpoint,
        keys.p256dh,
        keys.auth,
        zone
    )
    .execute(&db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/push/device", responses((status = 204)))]
async fn forget(session: Session, State(db): State<SqlitePool>) -> Result<StatusCode, ApiError> {
    sqlx::query!(
        "DELETE FROM push_devices WHERE token_hash = ?",
        session.token_hash
    )
    .execute(&db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
