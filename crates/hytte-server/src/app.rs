use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use sqlx::SqlitePool;
use tower_http::trace::TraceLayer;

use crate::auth;

pub fn router(db: SqlitePool) -> Router {
    let api = Router::new()
        .route("/healthz", get(healthz))
        .merge(auth::router());
    Router::new()
        .nest("/api/v1", api)
        .layer(TraceLayer::new_for_http())
        .with_state(db)
}

async fn healthz() -> StatusCode {
    StatusCode::NO_CONTENT
}
