use std::time::Duration;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use futures_util::{StreamExt, stream};
use hytte_core::Zone;
use hytte_ics::{Event, NotACalendar};
use serde::Deserialize;
use sqlx::SqlitePool;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::download::{Address, DownloadError, download};
use super::source::{SourceEvent, fill_all};
use super::{create, show_in_personal_project};
use crate::app::AppState;
use crate::auth::session::Session;
use crate::calendars::{Access, Color, SubscriptionId};
use crate::changes::Live;
use crate::db::begin_write;
use crate::error::ApiError;
use crate::users::{Name, UserId};
use crate::web_client::WebClient;

const AT_ONCE: usize = 8;

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error(transparent)]
    NotACalendar(#[from] NotACalendar),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl From<LoadError> for ApiError {
    fn from(error: LoadError) -> Self {
        match error {
            LoadError::Download(DownloadError::TooLarge) => Self::CalendarTooLarge,
            LoadError::Download(error) => {
                tracing::warn!("load a calendar address: {error}");
                Self::AddressUnreachable
            }
            LoadError::NotACalendar(_) => Self::NotACalendar,
            LoadError::Internal(error) => Self::Internal(error),
        }
    }
}

#[derive(Deserialize, ToSchema)]
struct CreateSubscription {
    name: Name,
    color: Color,
    address: Address,
    zone: Zone,
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(subscribe))
}

#[utoipa::path(
    post,
    path = "/subscriptions",
    request_body = CreateSubscription,
    responses((status = 204)),
)]
async fn subscribe(
    session: Session,
    State(db): State<SqlitePool>,
    State(live): State<Live>,
    State(web_client): State<WebClient>,
    Json(details): Json<CreateSubscription>,
) -> Result<StatusCode, ApiError> {
    let address = details.address;
    let zone = String::from(details.zone);
    let content = download(&web_client, &address)
        .await
        .map_err(LoadError::from)?;
    let events = parse(content.clone(), &zone).await?;
    let mut tx = begin_write(&db).await?;
    let id = create(&mut tx, &session.user, &details.name, &details.color).await?;
    sqlx::query!(
        "INSERT INTO ics_files (subscription_id, address, zone, content) VALUES (?, ?, ?, ?)",
        id,
        address,
        zone,
        content
    )
    .execute(&mut *tx)
    .await?;
    let changes =
        show_in_personal_project(&mut tx, id, &session.user, Access::Details, &events).await?;
    live.commit(tx, &changes).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn events(
    db: &SqlitePool,
    id: SubscriptionId,
    user_id: UserId,
) -> Result<Option<Vec<SourceEvent>>, LoadError> {
    let file = sqlx::query!(
        "SELECT content, zone FROM ics_files JOIN subscriptions ON id = subscription_id
         WHERE id = ? AND user_id = ?",
        id,
        user_id
    )
    .fetch_optional(db)
    .await
    .map_err(anyhow::Error::from)?;
    match file {
        None => Ok(None),
        Some(file) => parse(file.content, &file.zone).await.map(Some),
    }
}

struct Due {
    id: SubscriptionId,
    address: Address,
    zone: String,
}

pub async fn refresh_hourly(db: SqlitePool, live: Live, web_client: WebClient) {
    let mut hours = tokio::time::interval(Duration::from_hours(1));
    loop {
        hours.tick().await;
        if let Err(error) = refresh_all(&db, &live, &web_client).await {
            tracing::error!("refresh subscriptions: {error:#}");
        }
    }
}

async fn refresh_all(db: &SqlitePool, live: &Live, web_client: &WebClient) -> sqlx::Result<()> {
    let due = sqlx::query_as!(
        Due,
        r#"SELECT subscription_id AS "id: SubscriptionId", address AS "address: Address", zone
           FROM ics_files"#
    )
    .fetch_all(db)
    .await?;
    stream::iter(due)
        .for_each_concurrent(AT_ONCE, async |subscription| {
            if let Err(error) = refresh(db, live, web_client, &subscription).await {
                tracing::warn!("refresh subscription {:?}: {error}", subscription.id);
                let failed = sqlx::query!(
                    "UPDATE subscriptions SET failed = 1 WHERE id = ?",
                    subscription.id
                )
                .execute(db)
                .await;
                if let Err(error) = failed {
                    tracing::error!("mark a subscription as failed: {error}");
                }
            }
        })
        .await;
    Ok(())
}

async fn refresh(
    db: &SqlitePool,
    live: &Live,
    web_client: &WebClient,
    Due { id, address, zone }: &Due,
) -> Result<(), LoadError> {
    let content = download(web_client, address).await?;
    let events = parse(content.clone(), zone).await?;
    store(db, live, *id, content, &events).await?;
    Ok(())
}

async fn parse(content: String, zone: &str) -> Result<Vec<SourceEvent>, LoadError> {
    let zone: Zone = zone.parse().map_err(anyhow::Error::from)?;
    let calendar = tokio::task::spawn_blocking(move || hytte_ics::Calendar::parse(&content, &zone))
        .await
        .map_err(anyhow::Error::from)??;
    if calendar.unreadable > 0 {
        tracing::warn!(
            "a subscription has {} unreadable events",
            calendar.unreadable
        );
    }
    Ok(calendar.events.into_iter().map(SourceEvent::from).collect())
}

async fn store(
    db: &SqlitePool,
    live: &Live,
    id: SubscriptionId,
    content: String,
    events: &[SourceEvent],
) -> anyhow::Result<()> {
    let mut tx = begin_write(db).await?;
    sqlx::query!(
        "UPDATE ics_files SET content = ? WHERE subscription_id = ?",
        content,
        id
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query!(
        "UPDATE subscriptions SET loaded_at = unixepoch(), failed = 0 WHERE id = ?",
        id
    )
    .execute(&mut *tx)
    .await?;
    let changes = fill_all(&mut tx, id, events).await?;
    live.commit(tx, &changes).await?;
    Ok(())
}

impl From<Event> for SourceEvent {
    fn from(event: Event) -> Self {
        let occurrence = event.key.occurrence.map_or_default(|date| date.to_string());
        Self {
            source: format!("{occurrence} {}", event.key.uid),
            details: event.details,
            schedule: event.schedule,
            exceptions: event.exceptions,
            busy: event.busy,
            locked: false,
            answers: None,
            extras: Vec::new(),
        }
    }
}
