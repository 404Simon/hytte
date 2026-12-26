mod answers;
mod audience;
mod edit;
mod exceptions;
mod feed;
mod invites;
mod news;
mod occurrences;
mod reminders;
mod text;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use hytte_core::{Date, Schedule};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool, types};
use uuid::Uuid;

use self::audience::{Audience, set_audience};
use self::edit::Edit;
pub use self::feed::{SyncedEvent, changed_since};
pub use self::invites::{EventInvite, unanswered_invites};
pub use self::news::EventNews;
pub use self::text::Title;
use self::text::{Description, Location};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::{CalendarId, require_calendar};
use crate::changes::{Change, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::projects::{ProjectId, ProjectRole};
use crate::users::User;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create))
        .routes(routes!(change, remove))
        .routes(routes!(restore))
        .routes(routes!(split))
        .merge(exceptions::router())
        .merge(occurrences::router())
        .merge(answers::router())
        .merge(reminders::router())
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct EventId(Uuid);

impl From<EventId> for Uuid {
    fn from(EventId(id): EventId) -> Self {
        id
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct CreateEvent {
    id: EventId,
    calendar_id: CalendarId,
    title: Title,
    #[serde(default)]
    description: Description,
    #[serde(default)]
    location: Location,
    schedule: Schedule,
    #[serde(default)]
    audience: Audience,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ChangeEvent {
    calendar_id: Option<CalendarId>,
    title: Option<Title>,
    description: Option<Description>,
    location: Option<Location>,
    schedule: Option<Schedule>,
    audience: Option<Audience>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct SplitEvent {
    date: Date,
    new_id: EventId,
}

#[utoipa::path(post, path = "/events", request_body = CreateEvent, responses((status = 201)))]
async fn create(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Json(event): Json<CreateEvent>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    let project_id = require_calendar(
        &mut *tx,
        event.calendar_id,
        &session.user,
        ProjectRole::Editor,
    )
    .await?;
    let StoredSchedule {
        schedule,
        first_day,
        last_day,
    } = event.schedule.into();
    let created = sqlx::query!(
        "INSERT INTO events
           (id, calendar_id, title, description, location, schedule, first_day, last_day,
            created_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT DO NOTHING",
        event.id,
        event.calendar_id,
        event.title,
        event.description,
        event.location,
        schedule,
        first_day,
        last_day,
        session.user.id
    )
    .execute(&mut *tx)
    .await?;
    if created.rows_affected() == 0 {
        return Err(ApiError::Conflict);
    }
    set_audience(
        &mut tx,
        event.id,
        None,
        project_id,
        session.user.id,
        event.audience,
    )
    .await?;
    live.commit(tx, &[Change::updated(project_id, event.id)])
        .await?;
    Ok(StatusCode::CREATED)
}

#[utoipa::path(patch, path = "/events/{id}", request_body = ChangeEvent, responses((status = 204)))]
async fn change(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
    Json(changes): Json<ChangeEvent>,
) -> Result<StatusCode, ApiError> {
    let mut edit = Edit::open(&db, &session.user, id, None).await?;
    let old_project_id = edit.project_id;
    let project_id = match changes.calendar_id {
        None => old_project_id,
        Some(id) => require_calendar(edit.db(), id, &session.user, ProjectRole::Editor).await?,
    };
    sqlx::query!(
        "UPDATE events SET calendar_id = coalesce(?, calendar_id), title = coalesce(?, title),
           description = coalesce(?, description), location = coalesce(?, location)
         WHERE id = ?",
        changes.calendar_id,
        changes.title,
        changes.description,
        changes.location,
        id
    )
    .execute(edit.db())
    .await?;
    if let Some(schedule) = changes.schedule {
        exceptions::prune(edit.db(), id, &schedule).await?;
        set_schedule(edit.db(), id, schedule).await?;
    }
    if let Some(audience) = changes.audience {
        set_audience(edit.db(), id, None, project_id, session.user.id, audience).await?;
    }
    let updated = Change::updated(project_id, id);
    if project_id == old_project_id {
        edit.save(&live, &[updated]).await?;
    } else {
        edit.save(&live, &[Change::removed(old_project_id, id), updated])
            .await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/events/{id}", responses((status = 204)))]
async fn remove(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
) -> Result<StatusCode, ApiError> {
    let mut edit = Edit::open(&db, &session.user, id, None).await?;
    sqlx::query!(
        "UPDATE events SET deleted_at = unixepoch() WHERE id = ?",
        id
    )
    .execute(edit.db())
    .await?;
    let change = Change::removed(edit.project_id, id);
    edit.save(&live, &[change]).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/events/{id}/restore", responses((status = 204)))]
async fn restore(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    let calendar_id = sqlx::query_scalar!(
        r#"SELECT calendar_id AS "calendar_id: CalendarId" FROM events
           WHERE id = ? AND deleted_at IS NOT NULL"#,
        id
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;
    let project_id =
        require_calendar(&mut *tx, calendar_id, &session.user, ProjectRole::Editor).await?;
    let mut edit = Edit::start(tx, project_id, &session.user, id, None).await?;
    sqlx::query!("UPDATE events SET deleted_at = NULL WHERE id = ?", id)
        .execute(edit.db())
        .await?;
    edit.save(&live, &[Change::updated(project_id, id)]).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/events/{id}/split",
    request_body = SplitEvent,
    responses((status = 201)),
)]
async fn split(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
    Json(SplitEvent { date, new_id }): Json<SplitEvent>,
) -> Result<StatusCode, ApiError> {
    let mut tx = begin_write(&db).await?;
    let project_id = require_event(&mut *tx, id, &session.user, ProjectRole::Editor).await?;
    let (first, second) = load_schedule(&mut *tx, id)
        .await?
        .split(date)
        .ok_or(ApiError::NotFound)?;
    let copied = sqlx::query!(
        "INSERT INTO events
           (id, calendar_id, title, description, location, schedule, first_day, last_day,
            for_everyone, created_by)
         SELECT ?, calendar_id, title, description, location, schedule, first_day, last_day,
                for_everyone, created_by
         FROM events WHERE id = ? ON CONFLICT DO NOTHING",
        new_id,
        id
    )
    .execute(&mut *tx)
    .await?;
    if copied.rows_affected() == 0 {
        return Err(ApiError::Conflict);
    }
    exceptions::move_from(&mut tx, id, date, new_id).await?;
    audience::copy(&mut tx, id, date, new_id).await?;
    answers::copy(&mut tx, id, date, new_id).await?;
    news::move_from(&mut tx, id, date, new_id).await?;
    reminders::copy(&mut tx, id, new_id).await?;
    set_schedule(&mut tx, id, first).await?;
    set_schedule(&mut tx, new_id, second).await?;
    let changed = [id, new_id].map(|id| Change::updated(project_id, id));
    live.commit(tx, &changed).await?;
    Ok(StatusCode::CREATED)
}

struct StoredSchedule {
    schedule: types::Json<Schedule>,
    first_day: String,
    last_day: Option<String>,
}

impl From<Schedule> for StoredSchedule {
    fn from(schedule: Schedule) -> Self {
        let span = schedule.span();
        Self {
            first_day: span.first_day().to_string(),
            last_day: (!schedule.repeats()).then(|| span.last_day().to_string()),
            schedule: types::Json(schedule),
        }
    }
}

async fn set_schedule(
    db: &mut SqliteConnection,
    id: EventId,
    schedule: Schedule,
) -> sqlx::Result<()> {
    let StoredSchedule {
        schedule,
        first_day,
        last_day,
    } = schedule.into();
    sqlx::query!(
        "UPDATE events SET schedule = ?, first_day = ?, last_day = ? WHERE id = ?",
        schedule,
        first_day,
        last_day,
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

async fn load_schedule(db: impl SqliteExecutor<'_>, id: EventId) -> sqlx::Result<Schedule> {
    let types::Json(schedule) = sqlx::query_scalar!(
        r#"SELECT schedule AS "schedule: types::Json<Schedule>" FROM events WHERE id = ?"#,
        id
    )
    .fetch_one(db)
    .await?;
    Ok(schedule)
}

async fn require_event(
    db: impl SqliteExecutor<'_>,
    id: EventId,
    user: &User,
    minimum: ProjectRole,
) -> Result<ProjectId, ApiError> {
    let event = sqlx::query!(
        r#"SELECT project_id AS "project_id: ProjectId", role AS "role: ProjectRole"
           FROM live_events JOIN project_members USING (project_id)
           WHERE id = ? AND user_id = ?"#,
        id,
        user.id
    )
    .fetch_optional(db)
    .await?
    .ok_or(ApiError::NotFound)?;
    if event.role < minimum {
        return Err(ApiError::Forbidden);
    }
    Ok(event.project_id)
}

async fn yesterday(db: impl SqliteExecutor<'_>) -> anyhow::Result<Date> {
    let date = sqlx::query_scalar!(r#"SELECT date('now', '-1 day') AS "date!: String""#)
        .fetch_one(db)
        .await?;
    Ok(date.parse()?)
}
