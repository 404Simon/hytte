mod answers;
mod audience;
mod due;
mod edit;
mod exceptions;
mod extras;
mod feed;
mod following;
mod import;
mod invites;
mod news;
mod occurrences;
mod reminders;
mod text;
mod unsent;

use std::fmt;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use hytte_core::{Date, Schedule};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool, types};
use uuid::Uuid;

pub use self::answers::Answer;
use self::audience::{Audience, set_audience};
pub use self::due::{DueReminder, due_reminders};
use self::edit::Edit;
pub use self::exceptions::{Changes, EventException};
use self::extras::ChangeExtras;
pub use self::extras::{Attachment, Call, CallKind, Extras, Guest};
pub use self::feed::{SyncedEvent, changed_since};
pub use self::import::{ImportedEvent, import};
pub use self::invites::{EventInvite, unanswered_invites};
pub use self::news::EventNews;
pub use self::text::{Description, Location, Title};
pub use self::unsent::{Unsent, arrived, reject, sent, unsent_events};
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
use crate::users::{User, UserId};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create))
        .routes(routes!(change, remove))
        .routes(routes!(restore))
        .merge(exceptions::router())
        .merge(following::router())
        .merge(occurrences::router())
        .merge(answers::router())
        .merge(reminders::router())
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct EventId(Uuid);

impl fmt::Display for EventId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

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
    extras: Option<ChangeExtras>,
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
    extras: Option<ChangeExtras>,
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
    let content = EventContent {
        title: &event.title,
        description: &event.description,
        location: &event.location,
        schedule: event.schedule,
    };
    let created_by = Some(session.user.id);
    if !insert(&mut tx, event.id, event.calendar_id, content, created_by).await? {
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
    unsent::mark(&mut tx, event.id).await?;
    if let Some(changes) = event.extras {
        extras::change(&mut tx, event.id, changes).await?;
    }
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
    let updates = changes.apply(&mut edit, &session.user, id).await?;
    edit.save(&live, &updates).await?;
    Ok(StatusCode::NO_CONTENT)
}

impl ChangeEvent {
    async fn apply(
        self,
        edit: &mut Edit,
        user: &User,
        id: EventId,
    ) -> Result<Vec<Change>, ApiError> {
        let old_project_id = edit.project_id;
        let project_id = match self.calendar_id {
            None => old_project_id,
            Some(calendar_id) => {
                let project_id =
                    require_calendar(edit.db(), calendar_id, user, ProjectRole::Editor).await?;
                unsent::leave_calendar(edit.db(), id, calendar_id).await?;
                project_id
            }
        };
        sqlx::query!(
            "UPDATE events SET calendar_id = coalesce(?, calendar_id), title = coalesce(?, title),
               description = coalesce(?, description), location = coalesce(?, location)
             WHERE id = ?",
            self.calendar_id,
            self.title,
            self.description,
            self.location,
            id
        )
        .execute(edit.db())
        .await?;
        if let Some(schedule) = self.schedule {
            exceptions::prune(edit.db(), id, &schedule).await?;
            set_schedule(edit.db(), id, schedule).await?;
        }
        if let Some(audience) = self.audience {
            set_audience(edit.db(), id, None, project_id, user.id, audience).await?;
        }
        if let Some(changes) = self.extras {
            extras::change(edit.db(), id, changes).await?;
        }
        let updated = Change::updated(project_id, id);
        Ok(if project_id == old_project_id {
            vec![updated]
        } else {
            vec![Change::removed(old_project_id, id), updated]
        })
    }
}

#[utoipa::path(delete, path = "/events/{id}", responses((status = 204)))]
async fn remove(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Path(id): Path<EventId>,
) -> Result<StatusCode, ApiError> {
    let mut edit = Edit::open(&db, &session.user, id, None).await?;
    let removed = delete(&mut edit, id).await?;
    edit.save(&live, &[removed]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete(edit: &mut Edit, id: EventId) -> sqlx::Result<Change> {
    sqlx::query!(
        "UPDATE events SET deleted_at = unixepoch() WHERE id = ?",
        id
    )
    .execute(edit.db())
    .await?;
    Ok(Change::removed(edit.project_id, id))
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

struct EventContent<'a> {
    title: &'a Title,
    description: &'a Description,
    location: &'a Location,
    schedule: Schedule,
}

async fn insert(
    db: &mut SqliteConnection,
    id: EventId,
    calendar_id: CalendarId,
    content: EventContent<'_>,
    created_by: Option<UserId>,
) -> sqlx::Result<bool> {
    let StoredSchedule {
        schedule,
        first_day,
        last_day,
    } = content.schedule.into();
    let inserted = sqlx::query!(
        "INSERT INTO events
           (id, calendar_id, title, description, location, schedule, first_day, last_day,
            created_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT DO NOTHING",
        id,
        calendar_id,
        content.title,
        content.description,
        content.location,
        schedule,
        first_day,
        last_day,
        created_by
    )
    .execute(db)
    .await?;
    Ok(inserted.rows_affected() > 0)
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
        r#"SELECT project_id AS "project_id: ProjectId", role AS "role: ProjectRole",
                  locked OR coalesce(access, 'edit') <> 'edit' AS "read_only!: bool"
           FROM live_events JOIN project_members USING (project_id)
           WHERE id = ? AND user_id = ?"#,
        id,
        user.id
    )
    .fetch_optional(db)
    .await?
    .ok_or(ApiError::NotFound)?;
    if event.role < minimum || (event.read_only && minimum > ProjectRole::Viewer) {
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
