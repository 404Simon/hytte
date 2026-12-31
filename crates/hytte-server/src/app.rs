use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::extract::{FromRef, Request};
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn, map_response};
use axum::response::{IntoResponse, Response};
use sqlx::SqlitePool;
use tower_http::compression::CompressionLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;
use utoipa::openapi::path::{ParameterBuilder, ParameterIn};
use utoipa::openapi::schema::Type;
use utoipa::openapi::{Info, Object, OpenApi, Required, Server};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::auth;
use crate::auth::limit::Limiter;
use crate::changes::Live;
use crate::error::ApiError;
use crate::mail::Mailer;
use crate::monitoring::track_request;
use crate::networks::Networks;
use crate::push::{self, Push};
use crate::subscriptions::Google;
use crate::web_client::WebClient;
use crate::{
    calendars, events, feed, inbox, invites, projects, settings, sidebar, subscriptions, trash,
    users, web,
};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub db: SqlitePool,
    pub live: Live,
    pub limiter: Arc<Limiter>,
    pub mailer: Option<Arc<Mailer>>,
    pub trusted_proxies: Arc<Networks>,
    pub web_client: WebClient,
    pub google: Google,
    pub push: Push,
}

pub fn router(state: AppState, web_dir: &Path) -> Router {
    let api = Router::from(api())
        .fallback(async || StatusCode::NOT_FOUND)
        .layer(from_fn(refuse_cross_site_writes))
        .layer(SetResponseHeaderLayer::overriding(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ));
    web::router(web_dir)
        .nest("/api/v1", api)
        .layer(map_response(web::secure))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(from_fn(track_request))
        .with_state(state)
}

async fn refuse_cross_site_writes(request: Request, next: Next) -> Response {
    let elsewhere = request
        .headers()
        .get("sec-fetch-site")
        .is_some_and(|site| site != "same-origin" && site != "none");
    if elsewhere && !request.method().is_safe() {
        return ApiError::Forbidden.into_response();
    }
    next.run(request).await
}

pub fn openapi() -> OpenApi {
    let mut openapi = api().into_openapi();
    openapi.info = Info::new("Hytte", "1");
    openapi.servers = Some(vec![Server::new("/api/v1")]);
    for (path, item) in &mut openapi.paths.paths {
        let parameters: Vec<_> = path
            .split(['{', '}'])
            .skip(1)
            .step_by(2)
            .map(|name| {
                ParameterBuilder::new()
                    .name(name)
                    .parameter_in(ParameterIn::Path)
                    .required(Required::True)
                    .schema(Some(Object::with_type(Type::String)))
                    .build()
                    .into()
            })
            .collect();
        item.parameters = Some(parameters).filter(|parameters| !parameters.is_empty());
        for operation in [
            &mut item.get,
            &mut item.post,
            &mut item.put,
            &mut item.patch,
            &mut item.delete,
        ]
        .into_iter()
        .flatten()
        {
            operation.operation_id = None;
        }
    }
    openapi
}

fn api() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(healthz))
        .merge(auth::router())
        .merge(calendars::router())
        .merge(feed::router())
        .merge(events::router())
        .merge(inbox::router())
        .merge(invites::router())
        .merge(projects::router())
        .merge(push::router())
        .merge(settings::router())
        .merge(sidebar::router())
        .merge(subscriptions::router())
        .merge(trash::router())
        .merge(users::router())
}

#[utoipa::path(get, path = "/healthz", responses((status = 204)))]
async fn healthz() -> StatusCode {
    StatusCode::NO_CONTENT
}
