use std::str::FromStr;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::error::ApiError;
use crate::projects::{ProjectId, ProjectRole, require_role};
use crate::users::Name;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/calendars", get(list).post(create))
        .route(
            "/projects/{id}/calendars/{calendar_id}",
            put(replace).delete(remove),
        )
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
struct CalendarId(Uuid);

#[derive(Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
struct Color(String);

#[derive(Debug, thiserror::Error)]
#[error("a color looks like #1a2b3c")]
struct InvalidColor;

impl FromStr for Color {
    type Err = InvalidColor;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.strip_prefix('#') {
            Some(digits) if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()) => {
                Ok(Self(value.to_ascii_lowercase()))
            }
            _ => Err(InvalidColor),
        }
    }
}

impl TryFrom<String> for Color {
    type Error = InvalidColor;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

#[derive(Serialize)]
struct Calendar {
    id: CalendarId,
    name: Name,
    color: Color,
}

#[derive(Deserialize)]
struct CalendarDetails {
    name: Name,
    color: Color,
}

async fn list(
    session: Session,
    State(db): State<SqlitePool>,
    Path(project_id): Path<ProjectId>,
) -> Result<Json<Vec<Calendar>>, ApiError> {
    require_role(&db, project_id, &session.user, ProjectRole::Viewer).await?;
    let calendars = sqlx::query_as!(
        Calendar,
        r#"SELECT id AS "id: CalendarId", name AS "name: Name", color AS "color: Color"
           FROM calendars WHERE project_id = ? ORDER BY name COLLATE NOCASE, id"#,
        project_id
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(calendars))
}

async fn create(
    session: Session,
    State(db): State<SqlitePool>,
    Path(project_id): Path<ProjectId>,
    Json(CalendarDetails { name, color }): Json<CalendarDetails>,
) -> Result<(StatusCode, Json<Calendar>), ApiError> {
    require_role(&db, project_id, &session.user, ProjectRole::Editor).await?;
    let id = CalendarId(Uuid::now_v7());
    sqlx::query!(
        "INSERT INTO calendars (id, project_id, name, color) VALUES (?, ?, ?, ?)",
        id,
        project_id,
        name,
        color
    )
    .execute(&db)
    .await?;
    Ok((StatusCode::CREATED, Json(Calendar { id, name, color })))
}

async fn replace(
    session: Session,
    State(db): State<SqlitePool>,
    Path((project_id, id)): Path<(ProjectId, CalendarId)>,
    Json(CalendarDetails { name, color }): Json<CalendarDetails>,
) -> Result<StatusCode, ApiError> {
    require_role(&db, project_id, &session.user, ProjectRole::Editor).await?;
    let replaced = sqlx::query!(
        "UPDATE calendars SET name = ?, color = ? WHERE id = ? AND project_id = ?",
        name,
        color,
        id,
        project_id
    )
    .execute(&db)
    .await?;
    if replaced.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(
    session: Session,
    State(db): State<SqlitePool>,
    Path((project_id, id)): Path<(ProjectId, CalendarId)>,
) -> Result<StatusCode, ApiError> {
    require_role(&db, project_id, &session.user, ProjectRole::Editor).await?;
    let removed = sqlx::query!(
        "DELETE FROM calendars WHERE id = ? AND project_id = ?",
        id,
        project_id
    )
    .execute(&db)
    .await?;
    if removed.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
