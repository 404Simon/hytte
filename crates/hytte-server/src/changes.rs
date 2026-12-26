use axum::extract::{Path, Query, State};
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use axum::routing::get;
use axum::{Json, Router};
use futures_util::{Stream, stream};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool, SqliteTransaction};
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::{self, Calendar, CalendarId};
use crate::error::ApiError;
use crate::events::{self, EventId, SyncedEvent};
use crate::projects::{ProjectId, ProjectRole, require_role};
use crate::users::UserId;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/changes", get(list))
        .route("/live", get(listen))
}

#[derive(Clone, Copy)]
pub enum Item {
    Calendar(CalendarId),
    RestoredCalendar(CalendarId),
    Event(EventId),
    Removed(Uuid),
}

#[derive(Clone, Copy)]
enum Signal {
    Changed(ProjectId),
    Inbox(UserId),
    Shutdown,
}

#[derive(Clone)]
pub struct Live(broadcast::Sender<Signal>);

impl Live {
    pub fn new() -> Self {
        Self(broadcast::Sender::new(256))
    }

    pub async fn commit(
        &self,
        mut tx: SqliteTransaction<'_>,
        changes: &[(ProjectId, Item)],
    ) -> sqlx::Result<()> {
        for (project_id, item) in changes {
            record(&mut tx, *project_id, *item).await?;
        }
        tx.commit().await?;
        for (project_id, _) in changes {
            self.send(Signal::Changed(*project_id));
        }
        Ok(())
    }

    pub fn inbox_changed(&self, user_id: UserId) {
        self.send(Signal::Inbox(user_id));
    }

    pub fn shut_down(&self) {
        self.send(Signal::Shutdown);
    }

    fn send(&self, signal: Signal) {
        let _ = self.0.send(signal);
    }
}

async fn record(db: &mut SqliteConnection, project_id: ProjectId, item: Item) -> sqlx::Result<()> {
    let revision = sqlx::query_scalar!(
        "UPDATE projects SET revision = revision + 1 WHERE id = ? RETURNING revision",
        project_id
    )
    .fetch_one(&mut *db)
    .await?;
    let present = match item {
        Item::Calendar(id) => {
            calendars::set_revision(db, id, revision).await?;
            id.0
        }
        Item::RestoredCalendar(id) => {
            calendars::set_revision(db, id, revision).await?;
            events::set_revision_in(db, id, revision).await?;
            id.0
        }
        Item::Event(id) => {
            events::set_revision(db, id, revision).await?;
            id.0
        }
        Item::Removed(id) => {
            sqlx::query!(
                "INSERT OR REPLACE INTO removals (project_id, item_id, revision) VALUES (?, ?, ?)",
                project_id,
                id,
                revision
            )
            .execute(db)
            .await?;
            return Ok(());
        }
    };
    sqlx::query!(
        "DELETE FROM removals WHERE project_id = ? AND item_id = ?",
        project_id,
        present
    )
    .execute(db)
    .await?;
    Ok(())
}

#[derive(Deserialize)]
struct Since {
    #[serde(default)]
    since: i64,
}

#[derive(Serialize)]
struct Changes {
    revision: i64,
    calendars: Vec<Calendar>,
    events: Vec<SyncedEvent>,
    removed: Vec<Uuid>,
}

async fn list(
    session: Session,
    State(db): State<SqlitePool>,
    Path(project_id): Path<ProjectId>,
    Query(Since { since }): Query<Since>,
) -> Result<Json<Changes>, ApiError> {
    let mut snapshot = db.begin().await?;
    require_role(
        &mut *snapshot,
        project_id,
        &session.user,
        ProjectRole::Viewer,
    )
    .await?;
    let revision = sqlx::query_scalar!("SELECT revision FROM projects WHERE id = ?", project_id)
        .fetch_one(&mut *snapshot)
        .await?;
    let removed = sqlx::query_scalar!(
        r#"SELECT item_id AS "id: Uuid" FROM removals WHERE project_id = ? AND revision > ?"#,
        project_id,
        since
    )
    .fetch_all(&mut *snapshot)
    .await?;
    Ok(Json(Changes {
        revision,
        calendars: calendars::changed_since(&mut *snapshot, project_id, since, session.user.id)
            .await?,
        events: events::changed_since(&mut *snapshot, project_id, since, session.user.id).await?,
        removed,
    }))
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Update {
    Project { project_id: ProjectId },
    Inbox,
}

async fn listen(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
) -> Sse<impl Stream<Item = Result<Event, axum::Error>>> {
    let listener = Listener {
        session,
        db,
        signals: live.0.subscribe(),
    };
    let events = stream::unfold(listener, async |mut listener| {
        let update = listener.next().await?;
        let event = Event::default().json_data(update);
        Some((event, listener))
    });
    Sse::new(events).keep_alive(KeepAlive::default())
}

struct Listener {
    session: Session,
    db: SqlitePool,
    signals: broadcast::Receiver<Signal>,
}

impl Listener {
    async fn next(&mut self) -> Option<Update> {
        loop {
            let seen = match self.signals.recv().await.ok()? {
                Signal::Shutdown => return None,
                Signal::Inbox(user_id) if user_id != self.session.user.id => continue,
                Signal::Inbox(_) => {
                    let active = self.session.is_active(&self.db).await;
                    active.map(|active| active.then_some(Some(Update::Inbox)))
                }
                Signal::Changed(project_id) => {
                    let member = self.session.is_member(&self.db, project_id).await;
                    member.map(|member| {
                        member.map(|member| member.then_some(Update::Project { project_id }))
                    })
                }
            };
            match seen {
                Ok(Some(None)) => {}
                Ok(update) => return update.flatten(),
                Err(error) => {
                    tracing::error!("check a live connection: {error:#}");
                    return None;
                }
            }
        }
    }
}
