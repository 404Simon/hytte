use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::CalendarNews;
use crate::changes::Live;
use crate::error::ApiError;
use crate::events::{self, EventInvite, EventNews};
use crate::news::{self, News, NewsId};
use crate::projects::invites::{ReceivedInvite, received_by};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(show))
        .routes(routes!(mark_read))
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Inbox {
    project_invites: Vec<ReceivedInvite>,
    event_invites: Vec<EventInvite>,
    news: Vec<News<NewsContent>>,
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(untagged)]
enum NewsContent {
    Calendar(CalendarNews),
    Event(EventNews),
}

#[derive(Deserialize, ToSchema)]
struct MarkRead {
    until: NewsId,
}

#[utoipa::path(get, path = "/inbox", responses((status = 200, body = Inbox)))]
async fn show(session: Session, State(db): State<SqlitePool>) -> Result<Json<Inbox>, ApiError> {
    let mut snapshot = db.begin().await?;
    Ok(Json(Inbox {
        project_invites: received_by(&mut *snapshot, session.user.id).await?,
        event_invites: events::unanswered_invites(&mut snapshot, session.user.id).await?,
        news: news::list(&mut *snapshot, session.user.id).await?,
    }))
}

#[utoipa::path(post, path = "/inbox/read", request_body = MarkRead, responses((status = 204)))]
async fn mark_read(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    Json(MarkRead { until }): Json<MarkRead>,
) -> Result<StatusCode, ApiError> {
    news::mark_read(&db, session.user.id, until).await?;
    live.inbox_changed(session.user.id);
    Ok(StatusCode::NO_CONTENT)
}
