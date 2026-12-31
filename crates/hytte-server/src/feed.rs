use std::ops::ControlFlow;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use futures_util::{Stream, stream};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::sync::broadcast;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::{self, Calendar};
use crate::changes::{Live, Signal};
use crate::error::ApiError;
use crate::events::{self, SyncedEvent};
use crate::monitoring::LiveConnection;
use crate::projects::{ProjectId, ProjectRole, is_member, require_role};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list))
        .routes(routes!(listen))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct Since {
    #[serde(default)]
    #[param(required = false)]
    since: i64,
}

#[derive(Serialize, ToSchema)]
struct ProjectChanges {
    revision: i64,
    calendars: Vec<Calendar>,
    events: Vec<SyncedEvent>,
    removed: Vec<Uuid>,
}

#[utoipa::path(get, path = "/projects/{id}/changes", params(Since), responses((status = 200, body = ProjectChanges)))]
async fn list(
    session: Session,
    State(db): State<SqlitePool>,
    Path(project_id): Path<ProjectId>,
    Query(Since { since }): Query<Since>,
) -> Result<Json<ProjectChanges>, ApiError> {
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
    Ok(Json(ProjectChanges {
        revision,
        calendars: calendars::changed_since(&mut *snapshot, project_id, since, session.user.id)
            .await?,
        events: events::changed_since(&mut *snapshot, project_id, since, session.user.id).await?,
        removed,
    }))
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Update {
    #[serde(rename_all = "camelCase")]
    Project {
        project_id: ProjectId,
    },
    Projects,
    Inbox,
}

#[utoipa::path(
    get,
    path = "/live",
    responses((status = 200, body = Update, content_type = "text/event-stream")),
)]
async fn listen(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    headers: HeaderMap,
) -> Sse<impl Stream<Item = Result<Event, axum::Error>>> {
    let listener = Listener {
        session,
        db,
        signals: live.subscribe(),
        _connection: LiveConnection::open(&headers),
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
    _connection: LiveConnection,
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
            Signal::Projects(member) => (member == user_id).then_some(Update::Projects),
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
