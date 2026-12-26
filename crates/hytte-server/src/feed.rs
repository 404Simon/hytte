use std::ops::ControlFlow;

use axum::extract::{Path, Query, State};
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use axum::routing::get;
use axum::{Json, Router};
use futures_util::{Stream, stream};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::{self, Calendar};
use crate::changes::{Live, Signal};
use crate::error::ApiError;
use crate::events::{self, SyncedEvent};
use crate::projects::{ProjectId, ProjectRole, is_member, require_role};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/changes", get(list))
        .route("/live", get(listen))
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
        r#"SELECT item_id AS "id: Uuid" FROM item_revisions
           WHERE project_id = ? AND revision > ? AND removed"#,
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
        signals: live.subscribe(),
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
            let signal = self.signals.recv().await.ok()?;
            match self.update_for(signal).await {
                Ok(ControlFlow::Continue(None)) => {}
                Ok(ControlFlow::Continue(update)) => return update,
                Ok(ControlFlow::Break(())) => return None,
                Err(error) => {
                    tracing::error!("check a live connection: {error:#}");
                    return None;
                }
            }
        }
    }

    async fn update_for(&self, signal: Signal) -> sqlx::Result<ControlFlow<(), Option<Update>>> {
        let user_id = self.session.user.id;
        let update = match signal {
            Signal::Shutdown => return Ok(ControlFlow::Break(())),
            Signal::Inbox(recipient) => (recipient == user_id).then_some(Update::Inbox),
            Signal::Project(project_id) => is_member(&self.db, project_id, user_id)
                .await?
                .then_some(Update::Project { project_id }),
        };
        if update.is_some() && !self.session.is_active(&self.db).await? {
            return Ok(ControlFlow::Break(()));
        }
        Ok(ControlFlow::Continue(update))
    }
}
