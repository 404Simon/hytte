use std::sync::Arc;

use axum::Router;
use axum::extract::FromRef;
use axum::http::StatusCode;
use axum::routing::get;
use sqlx::SqlitePool;
use tower_http::trace::TraceLayer;

use crate::auth;
use crate::auth::limit::LoginLimit;
use crate::changes::Live;
use crate::client_ip::TrustedProxies;
use crate::mail::Mailer;
use crate::{calendars, changes, events, inbox, invites, projects, settings, trash, users};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub db: SqlitePool,
    pub live: Live,
    pub login_limit: Arc<LoginLimit>,
    pub mailer: Option<Arc<Mailer>>,
    pub trusted_proxies: Arc<TrustedProxies>,
}

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/healthz", get(healthz))
        .merge(auth::router())
        .merge(calendars::router())
        .merge(changes::router())
        .merge(events::router())
        .merge(inbox::router())
        .merge(invites::router())
        .merge(projects::router())
        .merge(settings::router())
        .merge(trash::router())
        .merge(users::router());
    Router::new()
        .nest("/api/v1", api)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn healthz() -> StatusCode {
    StatusCode::NO_CONTENT
}
