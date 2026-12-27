use std::str::FromStr;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool, types};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::changes::{Change, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::news::Subject;
use crate::projects::{ProjectId, ProjectRole, member_ids, require_role};
use crate::reminders::Reminders;
use crate::users::{Name, User, UserId};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, create))
        .routes(routes!(replace, remove))
        .routes(routes!(restore))
        .routes(routes!(personalize))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct CalendarId(pub Uuid);

impl From<CalendarId> for Uuid {
    fn from(CalendarId(id): CalendarId) -> Self {
        id
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Color(String);

#[derive(Debug, thiserror::Error)]
#[error("a color looks like #1a2b3c")]
pub struct InvalidColor;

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

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct SubscriptionId(pub Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Access {
    Busy,
    Details,
    Edit,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct Subscribed {
    id: SubscriptionId,
    access: Access,
}

#[derive(Serialize, ToSchema)]
pub struct Calendar {
    id: CalendarId,
    name: Name,
    color: Color,
    #[schema(value_type = Option<Subscribed>)]
    subscription: Option<types::Json<Subscribed>>,
    #[schema(value_type = Preferences)]
    preferences: types::Json<Preferences>,
}

#[derive(Default, Serialize, Deserialize, ToSchema)]
struct Preferences {
    color: Option<Color>,
    reminders: DefaultReminders,
}

#[derive(Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct DefaultReminders {
    timed: Reminders,
    all_day: Reminders,
}

#[derive(Deserialize, ToSchema)]
struct CalendarDetails {
    name: Name,
    color: Color,
}

#[utoipa::path(
    get,
    path = "/projects/{id}/calendars",
    responses((status = 200, body = Vec<Calendar>)),
)]
async fn list(
    session: Session,
    State(db): State<SqlitePool>,
    Path(project_id): Path<ProjectId>,
) -> Result<Json<Vec<Calendar>>, ApiError> {
    require_role(&db, project_id, &session.user, ProjectRole::Viewer).await?;
    Ok(Json(
        changed_since(&db, project_id, 0, session.user.id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/projects/{id}/calendars",
    request_body = CalendarDetails,
    responses((status = 201, body = Calendar)),
)]
async fn create(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(project_id): Path<ProjectId>,
    Json(CalendarDetails { name, color }): Json<CalendarDetails>,
) -> Result<(StatusCode, Json<Calendar>), ApiError> {
    let mut tx = begin_write(&db).await?;
    require_role(&mut *tx, project_id, &session.user, ProjectRole::Editor).await?;
    let id = CalendarId(Uuid::now_v7());
    sqlx::query!(
        "INSERT INTO calendars (id, project_id, name, color) VALUES (?, ?, ?, ?)",
        id,
        project_id,
        name,
        color
    )
    .execute(&mut *tx)
    .await?;
    live.commit(tx, &[Change::updated(project_id, id)]).await?;
    Ok((
        StatusCode::CREATED,
        Json(Calendar {
            id,
            name,
            color,
            subscription: None,
            preferences: types::Json::default(),
        }),
    ))
}

#[utoipa::path(
    put,
    path = "/projects/{id}/calendars/{calendar_id}",
    request_body = CalendarDetails,
    responses((status = 204)),
)]
async fn replace(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((project_id, id)): Path<(ProjectId, CalendarId)>,
    Json(CalendarDetails { name, color }): Json<CalendarDetails>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    require_role(&mut *tx, project_id, &session.user, ProjectRole::Editor).await?;
    let replaced = sqlx::query!(
        "UPDATE calendars SET name = ?, color = ?
         WHERE id = ? AND project_id = ? AND deleted_at IS NULL AND subscription_id IS NULL",
        name,
        color,
        id,
        project_id
    )
    .execute(&mut *tx)
    .await?;
    if replaced.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    live.commit(tx, &[Change::updated(project_id, id)]).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/projects/{id}/calendars/{calendar_id}", responses((status = 204)))]
async fn remove(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((project_id, id)): Path<(ProjectId, CalendarId)>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    require_role(&mut *tx, project_id, &session.user, ProjectRole::Editor).await?;
    let calendar = sqlx::query!(
        r#"SELECT subscription_id IS NOT NULL AS "subscribed!: bool",
                  personal_of IS NOT NULL AS "personal!: bool"
           FROM live_calendars JOIN projects ON projects.id = project_id
           WHERE live_calendars.id = ? AND project_id = ?"#,
        id,
        project_id
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    if calendar.subscribed && calendar.personal {
        return Err(ApiError::Forbidden);
    }
    tell_members(&mut tx, project_id, id, session.user.id, true).await?;
    if calendar.subscribed {
        sqlx::query!("DELETE FROM calendars WHERE id = ?", id)
            .execute(&mut *tx)
            .await?;
    } else {
        sqlx::query!(
            "UPDATE calendars SET deleted_at = unixepoch() WHERE id = ?",
            id
        )
        .execute(&mut *tx)
        .await?;
    }
    live.commit(tx, &[Change::removed(project_id, id)]).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/projects/{id}/calendars/{calendar_id}/restore",
    responses((status = 204)),
)]
async fn restore(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((project_id, id)): Path<(ProjectId, CalendarId)>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    require_role(&mut *tx, project_id, &session.user, ProjectRole::Editor).await?;
    let restored = sqlx::query!(
        "UPDATE calendars SET deleted_at = NULL
         WHERE id = ? AND project_id = ? AND deleted_at IS NOT NULL",
        id,
        project_id
    )
    .execute(&mut *tx)
    .await?;
    if restored.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    tell_members(&mut tx, project_id, id, session.user.id, false).await?;
    let event_ids = sqlx::query_scalar!(
        r#"SELECT id AS "id: Uuid" FROM live_events WHERE calendar_id = ?"#,
        id
    )
    .fetch_all(&mut *tx)
    .await?;
    let changes: Vec<_> = std::iter::once(id.into())
        .chain(event_ids)
        .map(|item_id: Uuid| Change::updated(project_id, item_id))
        .collect();
    live.commit(tx, &changes).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind")]
pub enum CalendarNews {
    #[serde(rename = "calendar")]
    Changed { name: Name, deleted: bool },
}

async fn tell_members(
    db: &mut SqliteConnection,
    project_id: ProjectId,
    id: CalendarId,
    caused_by: UserId,
    deleted: bool,
) -> anyhow::Result<()> {
    let name = sqlx::query_scalar!(
        r#"SELECT name AS "name: Name" FROM calendars WHERE id = ?"#,
        id
    )
    .fetch_one(&mut *db)
    .await?;
    let news = CalendarNews::Changed { name, deleted };
    let subject = Subject {
        project_id,
        item_id: id.into(),
        date: String::new(),
        caused_by,
    };
    for user_id in member_ids(&mut *db, project_id).await? {
        let unread = subject.take_unread(db, user_id, "calendar", None).await?;
        if unread.is_none() && user_id != caused_by {
            subject.tell(db, user_id, &news).await?;
        }
    }
    Ok(())
}

#[utoipa::path(
    put,
    path = "/projects/{id}/calendars/{calendar_id}/preferences",
    request_body = Preferences,
    responses((status = 204)),
)]
async fn personalize(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path((project_id, id)): Path<(ProjectId, CalendarId)>,
    Json(preferences): Json<Preferences>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    require_role(&mut *tx, project_id, &session.user, ProjectRole::Viewer).await?;
    let preferences = types::Json(preferences);
    let saved = sqlx::query!(
        "INSERT OR REPLACE INTO calendar_preferences (calendar_id, user_id, preferences)
         SELECT id, ?, ? FROM live_calendars WHERE id = ? AND project_id = ?",
        session.user.id,
        preferences,
        id,
        project_id
    )
    .execute(&mut *tx)
    .await?;
    if saved.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    live.commit(tx, &[Change::updated(project_id, id)]).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remind_by_default(
    db: &mut SqliteConnection,
    subscription_id: SubscriptionId,
    user_id: UserId,
    timed: Reminders,
) -> sqlx::Result<()> {
    let preferences = types::Json(Preferences {
        color: None,
        reminders: DefaultReminders {
            timed,
            all_day: Reminders::default(),
        },
    });
    sqlx::query!(
        "INSERT INTO calendar_preferences (calendar_id, user_id, preferences)
         SELECT id, ?, ? FROM calendars WHERE subscription_id = ?",
        user_id,
        preferences,
        subscription_id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn changed_since(
    db: impl SqliteExecutor<'_>,
    project_id: ProjectId,
    revision: i64,
    user_id: UserId,
) -> sqlx::Result<Vec<Calendar>> {
    let defaults = types::Json(Preferences::default());
    sqlx::query_as!(
        Calendar,
        r#"SELECT id AS "id: CalendarId", name AS "name: Name", color AS "color: Color",
                  iif(subscription_id IS NULL, NULL, json_object(
                    'id', lower(hex(subscription_id)), 'access', access
                  )) AS "subscription: types::Json<Subscribed>",
                  coalesce(preferences, ?) AS "preferences!: types::Json<Preferences>"
           FROM live_calendars
           JOIN item_revisions ON item_id = id AND item_revisions.project_id = live_calendars.project_id
           LEFT JOIN calendar_preferences ON calendar_id = id AND user_id = ?
           WHERE live_calendars.project_id = ? AND revision > ?
           ORDER BY name COLLATE NOCASE, id"#,
        defaults,
        user_id,
        project_id,
        revision
    )
    .fetch_all(db)
    .await
}

pub async fn require_calendar(
    db: impl SqliteExecutor<'_>,
    id: CalendarId,
    user: &User,
    minimum: ProjectRole,
) -> Result<ProjectId, ApiError> {
    let calendar = sqlx::query!(
        r#"SELECT project_id AS "project_id: ProjectId", role AS "role: ProjectRole",
                  coalesce(access, 'edit') <> 'edit' AS "read_only!: bool"
           FROM live_calendars JOIN project_members USING (project_id)
           WHERE id = ? AND user_id = ?"#,
        id,
        user.id
    )
    .fetch_optional(db)
    .await?
    .ok_or(ApiError::NotFound)?;
    if calendar.role < minimum || (calendar.read_only && minimum > ProjectRole::Viewer) {
        return Err(ApiError::Forbidden);
    }
    Ok(calendar.project_id)
}
