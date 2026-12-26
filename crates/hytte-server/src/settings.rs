use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::session::AdminSession;
use crate::error::ApiError;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(show, replace))
}

#[derive(Serialize, Deserialize, ToSchema)]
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

#[utoipa::path(get, path = "/admin/settings", responses((status = 200, body = Settings)))]
async fn show(_: AdminSession, State(db): State<SqlitePool>) -> Result<Json<Settings>, ApiError> {
    Ok(Json(Settings::load(&db).await?))
}

#[utoipa::path(put, path = "/admin/settings", request_body = Settings, responses((status = 204)))]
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
