use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::app::AppState;
use crate::auth::session::AdminSession;
use crate::error::ApiError;

pub fn router() -> Router<AppState> {
    Router::new().route("/admin/settings", get(show).put(replace))
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub owners_invite_new_people: bool,
}

impl Settings {
    pub async fn load(db: &SqlitePool) -> sqlx::Result<Self> {
        sqlx::query_as!(
            Self,
            r#"SELECT owners_invite_new_people AS "owners_invite_new_people: bool" FROM settings"#
        )
        .fetch_one(db)
        .await
    }
}

async fn show(_: AdminSession, State(db): State<SqlitePool>) -> Result<Json<Settings>, ApiError> {
    Ok(Json(Settings::load(&db).await?))
}

async fn replace(
    _: AdminSession,
    State(db): State<SqlitePool>,
    Json(settings): Json<Settings>,
) -> Result<StatusCode, ApiError> {
    sqlx::query!(
        "UPDATE settings SET owners_invite_new_people = ?",
        settings.owners_invite_new_people
    )
    .execute(&db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
