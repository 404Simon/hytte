use std::collections::{BTreeMap, BTreeSet};
use std::panic::AssertUnwindSafe;
use std::time::Duration;

use anyhow::{Context, anyhow};
use futures_util::{FutureExt, StreamExt, stream};
use hytte_core::{Date, Zone};
use reqwest::{Method, StatusCode};
use serde_json::{Map, Value};
use sqlx::{SqliteConnection, SqlitePool, types};
use tokio::sync::broadcast::error::RecvError;
use tokio::time::MissedTickBehavior;

use super::client::{AccountId, Google, GoogleError};
use super::resource::{
    self, Resource, original_start, write_answer, write_changes, write_event, write_extras,
};
use crate::calendars::{CalendarId, SubscriptionId};
use crate::changes::{Change, Live, Signal};
use crate::db::begin_write;
use crate::events::{Answer, Extras, ImportedEvent, Unsent, arrived, reject, sent, unsent_events};
use crate::projects::ProjectId;
use crate::subscriptions::source::{SourceCalendar, fill_all};
use crate::users::UserId;

const EVERY: Duration = Duration::from_mins(1);
const AT_ONCE: usize = 8;

struct Synced {
    subscription_id: SubscriptionId,
    account_id: AccountId,
    owner: UserId,
    calendar_id: String,
    sync_token: String,
    has_unsent: bool,
}

pub async fn sync(db: SqlitePool, live: Live, google: Google) {
    let mut signals = live.subscribe();
    let mut minutes = tokio::time::interval(EVERY);
    minutes.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        let load_all = tokio::select! {
            _ = minutes.tick() => true,
            signal = signals.recv() => match signal {
                Ok(Signal::Project(_)) | Err(RecvError::Lagged(_)) => false,
                Ok(Signal::Projects(_) | Signal::Inbox(_)) => continue,
                Ok(Signal::Shutdown) | Err(RecvError::Closed) => return,
            },
        };
        if let Err(error) = sync_all(&db, &live, &google, load_all).await {
            tracing::error!("sync with Google: {error:#}");
        }
    }
}

async fn sync_all(
    db: &SqlitePool,
    live: &Live,
    google: &Google,
    load_all: bool,
) -> sqlx::Result<()> {
    let calendars = sqlx::query_as!(
        Synced,
        r#"SELECT google_calendars.subscription_id AS "subscription_id: SubscriptionId",
                  account_id AS "account_id: AccountId", user_id AS "owner: UserId",
                  calendar_id, sync_token,
                  EXISTS(
                    SELECT 1 FROM unsent_removals
                    WHERE subscription_id = google_calendars.subscription_id
                  ) OR EXISTS(
                    SELECT 1 FROM imported_events
                    JOIN events ON events.id = event_id JOIN calendars ON calendars.id = events.calendar_id
                    WHERE unsent > 0 AND calendars.subscription_id = google_calendars.subscription_id
                  ) AS "has_unsent!: bool"
           FROM google_calendars JOIN google_accounts ON google_accounts.id = account_id
           WHERE NOT expired"#
    )
    .fetch_all(db)
    .await?;
    let due = calendars
        .into_iter()
        .filter(|calendar| load_all || calendar.has_unsent);
    stream::iter(due)
        .for_each_concurrent(AT_ONCE, async |calendar| {
            let synced = AssertUnwindSafe(calendar.sync(db, live, google))
                .catch_unwind()
                .await
                .unwrap_or_else(|_| Err(anyhow!("the sync panicked").into()));
            if let Err(error) = synced {
                tracing::warn!(
                    "sync the Google calendar {:?}: {error:#}",
                    calendar.subscription_id
                );
                let failed = sqlx::query!(
                    "UPDATE subscriptions SET failed = 1 WHERE id = ?",
                    calendar.subscription_id
                )
                .execute(db)
                .await;
                if let Err(error) = failed {
                    tracing::error!("mark a Google calendar as failed: {error}");
                }
            }
        })
        .await;
    Ok(())
}

impl Synced {
    async fn sync(&self, db: &SqlitePool, live: &Live, google: &Google) -> Result<(), GoogleError> {
        if self.has_unsent {
            self.send(db, live, google).await?;
        }
        self.load(db, live, google).await
    }

    async fn send(&self, db: &SqlitePool, live: &Live, google: &Google) -> Result<(), GoogleError> {
        let removals = sqlx::query_scalar!(
            "SELECT source FROM unsent_removals WHERE subscription_id = ?",
            self.subscription_id
        )
        .fetch_all(db)
        .await?;
        for source in removals {
            let deleted = self.delete(google, &source).await;
            let mut tx = begin_write(db).await?;
            match deleted {
                Ok(()) => self.forget(&mut tx, &source).await?,
                Err(GoogleError::Rejected { status, reason }) => {
                    tracing::warn!("Google rejected a removal with {status}: {reason}");
                }
                Err(error) => return Err(error),
            }
            sqlx::query!(
                "DELETE FROM unsent_removals WHERE subscription_id = ? AND source = ?",
                self.subscription_id,
                source
            )
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
        }
        let mut snapshot = db.begin().await?;
        let events = unsent_events(&mut snapshot, self.subscription_id, self.owner).await?;
        snapshot.commit().await?;
        let mut touched = vec![self.subscription_id];
        for event in events {
            touched.extend(event.moved_from);
            match self.send_event(db, google, &event).await {
                Ok(resources) => {
                    let mut tx = begin_write(db).await?;
                    if event.after.is_none() {
                        self.forget(&mut tx, &event.source).await?;
                    }
                    for resource in resources {
                        self.store(&mut tx, &resource).await?;
                    }
                    sent(&mut tx, event).await?;
                    tx.commit().await?;
                }
                Err(GoogleError::Rejected { status, reason }) => {
                    tracing::warn!("Google rejected an edit with {status}: {reason}");
                    let mut tx = begin_write(db).await?;
                    let project_id = sqlx::query_scalar!(
                        r#"SELECT project_id AS "project_id: ProjectId"
                           FROM events JOIN calendars ON calendars.id = calendar_id
                           WHERE events.id = ?"#,
                        event.id
                    )
                    .fetch_optional(&mut *tx)
                    .await?;
                    if let Some(project_id) = project_id {
                        let changes = reject(&mut tx, project_id, &event).await?;
                        live.commit(tx, changes.as_slice()).await?;
                    }
                }
                Err(error) => return Err(error),
            }
        }
        let mut tx = begin_write(db).await?;
        let mut changes = Vec::new();
        for subscription_id in touched {
            let calendar = calendar(&mut tx, subscription_id).await?;
            changes.extend(fill_all(&mut tx, subscription_id, &calendar).await?);
        }
        live.commit(tx, &changes).await?;
        Ok(())
    }

    async fn send_event(
        &self,
        db: &SqlitePool,
        google: &Google,
        event: &Unsent,
    ) -> Result<Vec<Resource>, GoogleError> {
        if let Some(old) = event.moved_from {
            self.fetch_from(db, google, old, event).await?;
        }
        let before = event.before.as_ref();
        let Some(after) = &event.after else {
            if before.is_some() {
                self.delete(google, &event.source).await?;
            }
            return Ok(Vec::new());
        };
        let mut stored = Vec::new();
        let fields = write_event(after, before);
        match before {
            None => stored.push(self.create(google, &event.source, fields).await?),
            Some(_) if fields.is_empty() => {}
            Some(_) => stored.push(self.patch(google, &event.source, fields).await?),
        }
        stored.extend(self.send_extras(google, after, before).await?);
        let kept = before.filter(|before| before.schedule == after.schedule);
        for (date, fields) in changed_dates(after, kept) {
            let instance = self.instance(google, event, after, date).await?;
            stored.push(self.patch(google, &instance, fields).await?);
        }
        let answers_before = before.and_then(|event| event.answers.as_ref());
        for (date, answer) in changed_answers(after.answers.as_ref(), answers_before)? {
            let email = self.invited_as(db, &event.source).await?;
            let id = match date {
                None => event.source.clone(),
                Some(date) => self.instance(google, event, after, date).await?,
            };
            let fields = write_answer(&email, answer);
            stored.push(self.patch(google, &id, fields).await?);
        }
        Ok(stored)
    }

    async fn fetch_from(
        &self,
        db: &SqlitePool,
        google: &Google,
        old: SubscriptionId,
        event: &Unsent,
    ) -> Result<(), GoogleError> {
        let calendar_id = sqlx::query_scalar!(
            "SELECT calendar_id FROM google_calendars WHERE subscription_id = ?",
            old
        )
        .fetch_one(db)
        .await?;
        let moved = google
            .move_event(
                self.account_id,
                &calendar_id,
                &event.source,
                &self.calendar_id,
            )
            .await;
        if !is_gone(&moved) {
            moved?;
        }
        let mut tx = begin_write(db).await?;
        sqlx::query!(
            "UPDATE OR REPLACE google_events SET subscription_id = ?1
             WHERE subscription_id = ?2
               AND (id = ?3 OR resource ->> '$.recurringEventId' = ?3)",
            self.subscription_id,
            old,
            event.source
        )
        .execute(&mut *tx)
        .await?;
        arrived(&mut tx, event.id, self.subscription_id).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn send_extras(
        &self,
        google: &Google,
        after: &ImportedEvent,
        before: Option<&ImportedEvent>,
    ) -> Result<Option<Resource>, GoogleError> {
        let after_extras = Extras::of_series(&after.extras);
        let before_extras = before.map(|event| Extras::of_series(&event.extras));
        let before_extras = before_extras.unwrap_or_default();
        if after_extras == before_extras {
            return Ok(None);
        }
        let path = ["calendars", &self.calendar_id, "events", &after.source];
        let current = google
            .send(self.account_id, Method::GET, &path, None)
            .await?;
        let current = serde_json::from_slice(&current).context("read an event from Google")?;
        let fields = write_extras(&after_extras, &before_extras, &current);
        if fields.is_empty() {
            return Ok(None);
        }
        Ok(Some(self.patch(google, &after.source, fields).await?))
    }

    async fn invited_as(&self, db: &SqlitePool, source: &str) -> Result<String, GoogleError> {
        let invitation = sqlx::query_scalar!(
            r#"SELECT resource AS "resource: types::Json<Resource>" FROM google_events
               WHERE subscription_id = ? AND id = ?"#,
            self.subscription_id,
            source
        )
        .fetch_optional(db)
        .await?;
        invitation
            .and_then(|types::Json(resource)| resource.invited_as().map(str::to_owned))
            .ok_or_else(|| GoogleError::Rejected {
                status: StatusCode::NOT_FOUND,
                reason: "the invitation is gone".to_owned(),
            })
    }

    async fn instance(
        &self,
        google: &Google,
        event: &Unsent,
        after: &ImportedEvent,
        date: Date,
    ) -> Result<String, GoogleError> {
        let start = original_start(&after.schedule, date);
        google
            .instance(self.account_id, &self.calendar_id, &event.source, &start)
            .await
    }

    async fn create(
        &self,
        google: &Google,
        id: &str,
        mut fields: Map<String, Value>,
    ) -> Result<Resource, GoogleError> {
        fields.insert("id".to_owned(), id.into());
        let path = ["calendars", &self.calendar_id, "events"];
        let created = google
            .send(
                self.account_id,
                Method::POST,
                &path,
                Some(&fields.clone().into()),
            )
            .await;
        match created {
            Err(GoogleError::Rejected {
                status: StatusCode::CONFLICT,
                ..
            }) => {
                fields.remove("id");
                fields.insert("status".to_owned(), "confirmed".into());
                self.patch(google, id, fields).await
            }
            created => read(&created?),
        }
    }

    async fn patch(
        &self,
        google: &Google,
        id: &str,
        fields: Map<String, Value>,
    ) -> Result<Resource, GoogleError> {
        let path = ["calendars", &self.calendar_id, "events", id];
        let changed = google
            .send(self.account_id, Method::PATCH, &path, Some(&fields.into()))
            .await?;
        read(&changed)
    }

    async fn delete(&self, google: &Google, id: &str) -> Result<(), GoogleError> {
        let path = ["calendars", &self.calendar_id, "events", id];
        let deleted = google
            .send(self.account_id, Method::DELETE, &path, None)
            .await;
        if !is_gone(&deleted) {
            deleted?;
        }
        Ok(())
    }

    async fn load(&self, db: &SqlitePool, live: &Live, google: &Google) -> Result<(), GoogleError> {
        let changes = google
            .changes(self.account_id, &self.calendar_id, Some(&self.sync_token))
            .await;
        let (changes, start_over) = match changes {
            Err(GoogleError::Rejected {
                status: StatusCode::GONE,
                ..
            }) => {
                let all = google
                    .changes(self.account_id, &self.calendar_id, None)
                    .await?;
                (all, true)
            }
            changes => (changes?, false),
        };
        let mut tx = begin_write(db).await?;
        let known = sqlx::query!(
            "UPDATE google_calendars SET sync_token = ?, zone = ?, editable = ?
             WHERE subscription_id = ?",
            changes.sync_token,
            changes.zone,
            changes.editable,
            self.subscription_id
        )
        .execute(&mut *tx)
        .await?;
        if known.rows_affected() == 0 {
            return Ok(());
        }
        sqlx::query!(
            "UPDATE subscriptions SET loaded_at = unixepoch(), failed = 0 WHERE id = ?",
            self.subscription_id
        )
        .execute(&mut *tx)
        .await?;
        if start_over {
            sqlx::query!(
                "DELETE FROM google_events WHERE subscription_id = ?",
                self.subscription_id
            )
            .execute(&mut *tx)
            .await?;
        }
        let mut updates = Vec::new();
        if !changes.editable {
            updates.extend(stop_editing(&mut tx, self.subscription_id).await?);
        }
        if start_over || !changes.events.is_empty() {
            for resource in &changes.events {
                self.store(&mut tx, resource).await?;
            }
            let calendar = calendar(&mut tx, self.subscription_id).await?;
            updates.extend(fill_all(&mut tx, self.subscription_id, &calendar).await?);
        }
        live.commit(tx, &updates).await?;
        Ok(())
    }

    async fn store(&self, db: &mut SqliteConnection, resource: &Resource) -> sqlx::Result<()> {
        store(db, self.subscription_id, resource).await
    }

    async fn forget(&self, db: &mut SqliteConnection, id: &str) -> sqlx::Result<()> {
        forget(db, self.subscription_id, id).await
    }
}

fn is_gone<T>(answer: &Result<T, GoogleError>) -> bool {
    matches!(
        answer,
        Err(GoogleError::Rejected {
            status: StatusCode::NOT_FOUND | StatusCode::GONE,
            ..
        })
    )
}

fn read(body: &[u8]) -> Result<Resource, GoogleError> {
    Ok(serde_json::from_slice(body).context("read an event from Google")?)
}

fn changed_dates(
    after: &ImportedEvent,
    before: Option<&ImportedEvent>,
) -> Vec<(Date, Map<String, Value>)> {
    let earlier: BTreeMap<_, _> = before
        .iter()
        .flat_map(|event| &event.exceptions)
        .map(|exception| (exception.date, exception))
        .collect();
    after
        .exceptions
        .iter()
        .filter_map(|exception| {
            let earlier = earlier.get(&exception.date);
            let was_cancelled = earlier.is_some_and(|earlier| earlier.cancelled);
            let mut fields = Map::new();
            if !exception.cancelled {
                let before = earlier
                    .filter(|earlier| !earlier.cancelled)
                    .map(|earlier| &earlier.changes);
                fields = write_changes(&exception.changes, before);
            }
            if exception.cancelled != was_cancelled {
                let status = if exception.cancelled {
                    "cancelled"
                } else {
                    "confirmed"
                };
                fields.insert("status".to_owned(), status.into());
            }
            (!fields.is_empty()).then_some((exception.date, fields))
        })
        .collect()
}

type Answers = BTreeMap<String, Answer>;

fn changed_answers(
    after: Option<&Answers>,
    before: Option<&Answers>,
) -> anyhow::Result<Vec<(Option<Date>, Option<Answer>)>> {
    let empty = Answers::new();
    let (after, before) = (after.unwrap_or(&empty), before.unwrap_or(&empty));
    let dates: BTreeSet<_> = after.keys().chain(before.keys()).collect();
    dates
        .into_iter()
        .filter(|date| after.get(*date) != before.get(*date))
        .map(|date| {
            let day = (!date.is_empty()).then(|| date.parse()).transpose()?;
            Ok((day, after.get(date).copied()))
        })
        .collect()
}

pub async fn store(
    db: &mut SqliteConnection,
    subscription_id: SubscriptionId,
    resource: &Resource,
) -> sqlx::Result<()> {
    if resource.is_cancelled() && resource.recurring_event_id.is_none() {
        return forget(db, subscription_id, &resource.id).await;
    }
    let content = types::Json(resource);
    sqlx::query!(
        "INSERT OR REPLACE INTO google_events (subscription_id, id, resource) VALUES (?, ?, ?)",
        subscription_id,
        resource.id,
        content
    )
    .execute(db)
    .await?;
    Ok(())
}

async fn forget(
    db: &mut SqliteConnection,
    subscription_id: SubscriptionId,
    id: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM google_events
         WHERE subscription_id = ?1 AND (id = ?2 OR resource ->> '$.recurringEventId' = ?2)",
        subscription_id,
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn calendar(
    db: &mut SqliteConnection,
    subscription_id: SubscriptionId,
) -> anyhow::Result<SourceCalendar> {
    let zone = sqlx::query_scalar!(
        "SELECT zone FROM google_calendars WHERE subscription_id = ?",
        subscription_id
    )
    .fetch_one(&mut *db)
    .await?;
    let zone: Zone = zone.parse()?;
    let resources = sqlx::query_scalar!(
        r#"SELECT resource AS "resource: types::Json<Resource>" FROM google_events
           WHERE subscription_id = ?"#,
        subscription_id
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|types::Json(resource)| resource)
    .collect();
    Ok(resource::calendar(resources, &zone))
}

async fn stop_editing(
    db: &mut SqliteConnection,
    subscription_id: SubscriptionId,
) -> sqlx::Result<Vec<Change>> {
    let calendars = sqlx::query!(
        r#"UPDATE calendars SET access = 'details'
           WHERE subscription_id = ? AND access = 'edit' AND deleted_at IS NULL
           RETURNING project_id AS "project_id: ProjectId", id AS "id: CalendarId""#,
        subscription_id
    )
    .fetch_all(db)
    .await?;
    Ok(calendars
        .into_iter()
        .map(|calendar| Change::updated(calendar.project_id, calendar.id))
        .collect())
}
