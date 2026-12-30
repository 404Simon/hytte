use std::time::Duration;

use axum::Json;
use axum::extract::{Path, State};
use serde::Serialize;
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::session::{self, Session};
use crate::auth::{known_networks, reset};
use crate::calendars::{CalendarId, Color};
use crate::error::ApiError;
use crate::events::{EventId, Title};
use crate::news;
use crate::projects::{ProjectId, ProjectRole, require_role};
use crate::users::Name;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(show))
}

#[derive(Serialize, ToSchema)]
struct Trash {
    calendars: Vec<TrashedCalendar>,
    events: Vec<TrashedEvent>,
    occurrences: Vec<TrashedOccurrence>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct TrashedCalendar {
    id: CalendarId,
    name: Name,
    color: Color,
    deleted_at: i64,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct TrashedEvent {
    id: EventId,
    calendar_id: CalendarId,
    title: Title,
    #[schema(format = Date)]
    first_day: String,
    deleted_at: i64,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct TrashedOccurrence {
    event_id: EventId,
    #[schema(format = Date)]
    date: String,
    title: Title,
    deleted_at: i64,
}

#[utoipa::path(get, path = "/projects/{id}/trash", responses((status = 200, body = Trash)))]
async fn show(
    session: Session,
    State(db): State<SqlitePool>,
    Path(project_id): Path<ProjectId>,
) -> Result<Json<Trash>, ApiError> {
    require_role(&db, project_id, &session.user, ProjectRole::Editor).await?;
    let calendars = sqlx::query_as!(
        TrashedCalendar,
        r#"SELECT id AS "id: CalendarId", name AS "name: Name", color AS "color: Color",
                  deleted_at AS "deleted_at!"
           FROM calendars WHERE project_id = ? AND deleted_at IS NOT NULL
           ORDER BY deleted_at DESC, id"#,
        project_id
    )
    .fetch_all(&db)
    .await?;
    let events = sqlx::query_as!(
        TrashedEvent,
        r#"SELECT events.id AS "id: EventId", calendar_id AS "calendar_id: CalendarId",
                  title AS "title: Title", first_day, events.deleted_at AS "deleted_at!"
           FROM events JOIN live_calendars ON live_calendars.id = calendar_id
           WHERE project_id = ? AND events.deleted_at IS NOT NULL
           ORDER BY events.deleted_at DESC, events.id"#,
        project_id
    )
    .fetch_all(&db)
    .await?;
    let occurrences = sqlx::query_as!(
        TrashedOccurrence,
        r#"SELECT event_id AS "event_id: EventId", date,
                  coalesce(changes ->> '$.title', title) AS "title!: Title",
                  cancelled_at AS "deleted_at!"
           FROM event_exceptions JOIN live_events ON id = event_id
           WHERE project_id = ? AND coalesce(access, 'edit') = 'edit' AND cancelled_at > unixepoch('now', '-30 days')
           ORDER BY cancelled_at DESC, event_id, date"#,
        project_id
    )
    .fetch_all(&db)
    .await?;
    Ok(Json(Trash {
        calendars,
        events,
        occurrences,
    }))
}

pub async fn purge_hourly(db: SqlitePool) {
    let mut hours = tokio::time::interval(Duration::from_hours(1));
    loop {
        hours.tick().await;
        for purged in [
            purge(&db).await,
            news::purge_read(&db).await,
            session::delete_expired(&db).await,
            reset::delete_expired(&db).await,
            known_networks::delete_old(&db).await,
        ] {
            if let Err(error) = purged {
                tracing::error!("delete old data: {error:#}");
            }
        }
    }
}

async fn purge(db: &SqlitePool) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM calendars WHERE deleted_at <= unixepoch('now', '-30 days')")
        .execute(db)
        .await?;
    sqlx::query!("DELETE FROM events WHERE deleted_at <= unixepoch('now', '-30 days')")
        .execute(db)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_trash_empties_after_30_days() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::open(dir.path()).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO projects (id, name) VALUES (x'01', 'Band');
             INSERT INTO calendars (id, project_id, name, color, deleted_at) VALUES
               (x'02', x'01', 'Kept', '#33b679', NULL),
               (x'03', x'01', 'Recent', '#33b679', unixepoch('now', '-29 days')),
               (x'04', x'01', 'Old', '#33b679', unixepoch('now', '-30 days'));
             INSERT INTO events
               (id, calendar_id, title, description, location, schedule, first_day, deleted_at)
             VALUES
               (x'05', x'02', 'Kept', '', '', '', '', NULL),
               (x'06', x'02', 'Recent', '', '', '', '', unixepoch('now', '-29 days')),
               (x'07', x'02', 'Old', '', '', '', '', unixepoch('now', '-30 days')),
               (x'08', x'04', 'In old calendar', '', '', '', '', NULL);",
        )
        .execute(&db)
        .await
        .unwrap();

        purge(&db).await.unwrap();

        let left: Vec<String> =
            sqlx::query_scalar("SELECT name FROM calendars UNION ALL SELECT title FROM events")
                .fetch_all(&db)
                .await
                .unwrap();
        assert_eq!(left, ["Kept", "Recent", "Kept", "Recent"]);
    }
}
