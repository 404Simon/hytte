use std::time::Duration;

use futures_util::{StreamExt, stream};
use hytte_core::{Shape, Zone};
use jiff::{SignedDuration, Timestamp};
use serde::Serialize;
use sqlx::SqlitePool;

use super::message::Recipient;
use super::{Delivery, Push};
use crate::events::{DueReminder, due_reminders};
use crate::language::Language;
use crate::users::UserId;

const MINUTE: u64 = 60;
const CATCH_UP: SignedDuration = SignedDuration::from_hours(1);
const KEEP_AT_LEAST: Duration = Duration::from_mins(10);
const AT_ONCE: usize = 8;

pub async fn send_every_minute(db: SqlitePool, push: Push) {
    loop {
        if let Err(error) = send_due(&db, &push).await {
            tracing::error!("send reminders: {error:#}");
        }
        let now = Timestamp::now().as_second().unsigned_abs();
        tokio::time::sleep(Duration::from_secs(MINUTE - now % MINUTE)).await;
    }
}

struct Device {
    endpoint: String,
    recipient: Recipient,
    zone: Zone,
    user_id: UserId,
    language: Language,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Notification<'a> {
    id: String,
    title: &'a str,
    location: &'a str,
    start: String,
    all_day: bool,
    language: Language,
}

async fn send_due(db: &SqlitePool, push: &Push) -> anyhow::Result<()> {
    let now = Timestamp::now();
    let sent_until = sqlx::query_scalar!("SELECT reminded_until FROM settings")
        .fetch_one(db)
        .await?;
    let after = Timestamp::from_second(sent_until)?.max(now - CATCH_UP);
    for device in devices(db).await? {
        let due = due_reminders(db, device.user_id, &device.zone, after, now).await?;
        stream::iter(due)
            .for_each_concurrent(AT_ONCE, async |reminder| {
                if let Err(error) = device.remind(db, push, &reminder, now).await {
                    tracing::warn!("send a reminder: {error:#}");
                }
            })
            .await;
    }
    let sent_until = now.as_second();
    sqlx::query!("UPDATE settings SET reminded_until = ?", sent_until)
        .execute(db)
        .await?;
    Ok(())
}

async fn devices(db: &SqlitePool) -> anyhow::Result<Vec<Device>> {
    sqlx::query!(
        r#"SELECT endpoint, public_key, secret, zone, user_id AS "user_id: UserId",
                  language AS "language: Language"
           FROM push_devices JOIN sessions USING (token_hash) JOIN users ON users.id = user_id"#
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|device| {
        Ok(Device {
            endpoint: device.endpoint,
            recipient: Recipient {
                public_key: device.public_key,
                secret: device.secret,
            },
            zone: device.zone.parse()?,
            user_id: device.user_id,
            language: device.language,
        })
    })
    .collect()
}

impl Device {
    async fn remind(
        &self,
        db: &SqlitePool,
        push: &Push,
        reminder: &DueReminder,
        now: Timestamp,
    ) -> anyhow::Result<()> {
        let content = serde_json::to_vec(&self.describe(reminder))?;
        let until_start = Duration::try_from(reminder.start.duration_since(now));
        let keep = until_start.unwrap_or_default().max(KEEP_AT_LEAST);
        let endpoint = self.endpoint.parse()?;
        match push
            .send(&endpoint, &self.recipient, &content, keep)
            .await?
        {
            Delivery::Accepted => {}
            Delivery::DeviceGone => {
                sqlx::query!("DELETE FROM push_devices WHERE endpoint = ?", self.endpoint)
                    .execute(db)
                    .await?;
            }
        }
        Ok(())
    }

    fn describe<'a>(&self, reminder: &'a DueReminder) -> Notification<'a> {
        let texts = &self.language.texts().calendar;
        let title = match reminder.title.as_str() {
            "" if reminder.locked => &texts.busy,
            "" => &texts.untitled,
            title => title,
        };
        let (start, all_day) = match reminder.span.shape() {
            Shape::AllDay { start, .. } => (start.to_string(), true),
            Shape::Timed { .. } => (reminder.start.to_string(), false),
        };
        Notification {
            id: format!("{}_{}", reminder.event_id, reminder.date),
            title,
            location: reminder.location.as_str(),
            start,
            all_day,
            language: self.language,
        }
    }
}
