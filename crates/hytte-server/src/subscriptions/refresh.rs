use std::time::Duration;

use futures_util::{StreamExt, stream};
use hytte_core::Zone;
use hytte_ics::{Details, Event, Exception, NotACalendar};
use sqlx::{SqliteConnection, SqlitePool};

use super::download::{Address, DownloadError, Downloader};
use crate::calendars::{Access, CalendarId, SubscriptionId};
use crate::changes::{Change, Live};
use crate::db::begin_write;
use crate::events::{Changes, Description, EventException, ImportedEvent, Location, Title, import};
use crate::projects::ProjectId;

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

pub struct Link {
    pub project_id: ProjectId,
    pub calendar_id: CalendarId,
    pub access: Access,
}

struct Due {
    id: SubscriptionId,
    address: Address,
    zone: String,
}

pub async fn refresh_hourly(db: SqlitePool, live: Live, downloader: Downloader) {
    let mut hours = tokio::time::interval(Duration::from_hours(1));
    loop {
        hours.tick().await;
        if let Err(error) = refresh_all(&db, &live, &downloader).await {
            tracing::error!("refresh subscriptions: {error:#}");
        }
    }
}

async fn refresh_all(db: &SqlitePool, live: &Live, downloader: &Downloader) -> sqlx::Result<()> {
    let due = sqlx::query_as!(
        Due,
        r#"SELECT id AS "id: SubscriptionId", address AS "address: Address",
                  zone FROM subscriptions"#
    )
    .fetch_all(db)
    .await?;
    stream::iter(due)
        .for_each_concurrent(AT_ONCE, async |subscription| {
            if let Err(error) = refresh(db, live, downloader, &subscription).await {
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
    downloader: &Downloader,
    Due { id, address, zone }: &Due,
) -> Result<(), LoadError> {
    let content = downloader.download(address).await?;
    let events = parse(content.clone(), zone).await?;
    store(db, live, *id, content, &events).await?;
    Ok(())
}

pub async fn parse(content: String, zone: &str) -> Result<Vec<Event>, LoadError> {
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
    Ok(calendar.events)
}

async fn store(
    db: &SqlitePool,
    live: &Live,
    id: SubscriptionId,
    content: String,
    events: &[Event],
) -> anyhow::Result<()> {
    let mut tx = begin_write(db).await?;
    sqlx::query!(
        "UPDATE subscriptions SET content = ?, loaded_at = unixepoch(), failed = 0 WHERE id = ?",
        content,
        id
    )
    .execute(&mut *tx)
    .await?;
    let links = sqlx::query_as!(
        Link,
        r#"SELECT project_id AS "project_id: ProjectId", id AS "calendar_id: CalendarId",
                  access AS "access!: Access"
           FROM calendars WHERE subscription_id = ?"#,
        id
    )
    .fetch_all(&mut *tx)
    .await?;
    let mut changes = Vec::new();
    for link in &links {
        changes.extend(fill(&mut tx, link, events).await?);
    }
    live.commit(tx, &changes).await?;
    Ok(())
}

pub async fn fill(
    db: &mut SqliteConnection,
    link: &Link,
    events: &[Event],
) -> anyhow::Result<Vec<Change>> {
    let events = events
        .iter()
        .filter(|event| match link.access {
            Access::Details => true,
            Access::Busy => event.busy,
        })
        .map(|event| imported(event, link.access))
        .collect();
    import(db, link.project_id, link.calendar_id, events).await
}

fn imported(event: &Event, access: Access) -> ImportedEvent {
    let occurrence = event.key.occurrence.map_or_default(|date| date.to_string());
    let (title, description, location) = visible(&event.details, access);
    ImportedEvent {
        source: format!("{occurrence} {}", event.key.uid),
        title,
        description,
        location,
        schedule: event.schedule.clone(),
        exceptions: event
            .exceptions
            .iter()
            .map(|(date, exception)| EventException {
                date: *date,
                cancelled: matches!(exception, Exception::Cancelled),
                changes: match exception {
                    Exception::Cancelled => Changes::default(),
                    Exception::Changed { details, span } => {
                        let (title, description, location) = visible(details, access);
                        Changes {
                            title: Some(title),
                            description: Some(description),
                            location: Some(location),
                            span: Some(span.clone()),
                            audience: None,
                        }
                    }
                },
            })
            .collect(),
    }
}

fn visible(details: &Details, access: Access) -> (Title, Description, Location) {
    match access {
        Access::Busy => Default::default(),
        Access::Details => (
            Title::shortened(&details.title),
            Description::shortened(&details.description),
            Location::shortened(&details.location),
        ),
    }
}
