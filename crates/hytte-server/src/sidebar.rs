use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, types};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::CalendarId;
use crate::changes::Live;
use crate::error::ApiError;
use crate::projects::ProjectId;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(show, arrange))
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Sidebar {
    project_order: Vec<ProjectId>,
    calendar_order: Vec<CalendarId>,
    hidden_projects: Vec<ProjectId>,
    hidden_calendars: Vec<CalendarId>,
}

#[utoipa::path(get, path = "/sidebar", responses((status = 200, body = Sidebar)))]
async fn show(session: Session, State(db): State<SqlitePool>) -> Result<Json<Sidebar>, ApiError> {
    let types::Json(sidebar) = sqlx::query_scalar!(
        r#"SELECT sidebar AS "sidebar: types::Json<Sidebar>" FROM users WHERE id = ?"#,
        session.user.id
    )
    .fetch_one(&db)
    .await?;
    Ok(Json(sidebar))
}

#[utoipa::path(put, path = "/sidebar", request_body = Sidebar, responses((status = 204)))]
async fn arrange(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Json(sidebar): Json<Sidebar>,
) -> Result<StatusCode, ApiError> {
    let sidebar = types::Json(sidebar);
    sqlx::query!(
        "UPDATE users SET sidebar = ? WHERE id = ?",
        sidebar,
        session.user.id
    )
    .execute(&db)
    .await?;
    live.projects_changed([session.user.id]);
    Ok(StatusCode::NO_CONTENT)
}
