use std::collections::BTreeMap;

use hytte_core::{Date, Schedule};
use hytte_ics::{Details, Exception};
use sqlx::SqliteConnection;

use crate::calendars::{Access, CalendarId, SubscriptionId};
use crate::changes::Change;
use crate::events::{
    Answer, Changes, Description, EventException, Extras, ImportedEvent, Location, Title, import,
};
use crate::projects::ProjectId;
use crate::users::UserId;

pub struct SourceEvent {
    pub source: String,
    pub details: Details,
    pub schedule: Schedule,
    pub exceptions: BTreeMap<Date, Exception>,
    pub busy: bool,
    pub private: bool,
    pub locked: bool,
    pub answers: Option<BTreeMap<String, Answer>>,
    pub extras: Vec<Extras>,
}

pub struct Link {
    pub project_id: ProjectId,
    pub calendar_id: CalendarId,
    access: Access,
    owner: UserId,
    personal: bool,
}

impl Link {
    pub async fn load(db: &mut SqliteConnection, id: CalendarId) -> sqlx::Result<Self> {
        sqlx::query_as!(
            Self,
            r#"SELECT project_id AS "project_id: ProjectId", calendars.id AS "calendar_id: CalendarId",
                      access AS "access!: Access", user_id AS "owner: UserId",
                      personal_of IS NOT NULL AS "personal!: bool"
               FROM calendars
               JOIN subscriptions ON subscriptions.id = subscription_id
               JOIN projects ON projects.id = project_id
               WHERE calendars.id = ?"#,
            id
        )
        .fetch_one(db)
        .await
    }

    fn show(&self, event: &SourceEvent) -> Option<ImportedEvent> {
        let busy_only = self.access == Access::Busy;
        let invited_elsewhere = event.answers.is_some() && !self.personal;
        if (busy_only && !event.busy) || (!busy_only && invited_elsewhere) {
            return None;
        }
        let hidden = busy_only || (event.private && !self.personal);
        let visible = |details: &Details| {
            if hidden {
                Default::default()
            } else {
                (
                    Title::shortened(&details.title),
                    Description::shortened(&details.description),
                    Location::shortened(&details.location),
                )
            }
        };
        let (title, description, location) = visible(&event.details);
        let exceptions = event.exceptions.iter().map(|(date, exception)| {
            let changes = match exception {
                Exception::Cancelled => Changes::default(),
                Exception::Changed { details, span } => {
                    let (title, description, location) = visible(details);
                    Changes {
                        title: Some(title),
                        description: Some(description),
                        location: Some(location),
                        span: Some(span.clone()),
                        audience: None,
                    }
                }
            };
            EventException {
                date: *date,
                cancelled: matches!(exception, Exception::Cancelled),
                changes,
            }
        });
        Some(ImportedEvent {
            source: event.source.clone(),
            title,
            description,
            location,
            schedule: event.schedule.clone(),
            exceptions: exceptions.collect(),
            answers: event.answers.clone().filter(|_| !hidden),
            extras: if self.personal && !hidden {
                event.extras.clone()
            } else {
                Vec::new()
            },
            locked: hidden || event.locked,
        })
    }
}

pub async fn fill(
    db: &mut SqliteConnection,
    link: &Link,
    events: &[SourceEvent],
) -> anyhow::Result<Vec<Change>> {
    let shown = events.iter().filter_map(|event| link.show(event)).collect();
    import(db, link.project_id, link.calendar_id, link.owner, shown).await
}

pub async fn fill_all(
    db: &mut SqliteConnection,
    id: SubscriptionId,
    events: &[SourceEvent],
) -> anyhow::Result<Vec<Change>> {
    let calendar_ids = sqlx::query_scalar!(
        r#"SELECT id AS "id: CalendarId" FROM calendars WHERE subscription_id = ?"#,
        id
    )
    .fetch_all(&mut *db)
    .await?;
    let mut changes = Vec::new();
    for calendar_id in calendar_ids {
        let link = Link::load(db, calendar_id).await?;
        changes.extend(fill(db, &link, events).await?);
    }
    Ok(changes)
}
