use hytte_core::{Date, Schedule};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, types};

use super::answers::Answer;
use super::audience::{date_key, is_for};
use super::exceptions::Changes;
use super::text::{Location, Title};
use super::{EventId, yesterday};
use utoipa::ToSchema;

use crate::news::Subject;
use crate::projects::{ProjectId, member_ids};
use crate::users::UserId;

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind")]
pub enum EventNews {
    #[serde(rename = "eventChanged")]
    Changed {
        title: Title,
        before: Box<EventDetails>,
        after: Box<EventDetails>,
    },
    #[serde(rename = "eventAnswered")]
    Answered {
        title: Title,
        answer: Option<Answer>,
    },
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct EventDetails {
    cancelled: bool,
    schedule: Schedule,
    location: Location,
}

pub async fn move_from(
    db: &mut SqliteConnection,
    id: EventId,
    date: Date,
    new_id: EventId,
) -> sqlx::Result<()> {
    let date = date.to_string();
    sqlx::query!(
        "UPDATE news SET item_id = ? WHERE item_id = ? AND date >= ?",
        new_id,
        id,
        date
    )
    .execute(db)
    .await?;
    Ok(())
}

pub struct Watch {
    project_id: ProjectId,
    event_id: EventId,
    date: Option<Date>,
    before: Box<EventDetails>,
    audience: Vec<UserId>,
}

impl Watch {
    pub async fn start(
        db: &mut SqliteConnection,
        project_id: ProjectId,
        event_id: EventId,
        date: Option<Date>,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            project_id,
            event_id,
            date,
            before: Box::new(EventDetails::load(db, event_id, date).await?),
            audience: audience(db, project_id, event_id, date).await?,
        })
    }

    pub async fn finish(self, db: &mut SqliteConnection, caused_by: UserId) -> anyhow::Result<()> {
        let after = Box::new(EventDetails::load(db, self.event_id, self.date).await?);
        let yesterday = yesterday(&mut *db).await?;
        let over = self.before.schedule.is_over(yesterday) && after.schedule.is_over(yesterday);
        if self.before == after || over {
            return Ok(());
        }
        let subject = Subject {
            project_id: self.project_id,
            item_id: self.event_id.into(),
            date: date_key(self.date),
            caused_by,
        };
        let title = load_title(db, self.event_id, &subject.date).await?;
        for user_id in self.audience {
            if user_id == caused_by {
                continue;
            }
            let unread = subject
                .take_unread(db, user_id, "eventChanged", None)
                .await?
                .map(serde_json::from_value)
                .transpose()?;
            let before = match unread {
                Some(EventNews::Changed { before, .. }) => before,
                _ => self.before.clone(),
            };
            if before != after {
                let content = EventNews::Changed {
                    title: title.clone(),
                    before,
                    after: after.clone(),
                };
                subject.tell(db, user_id, content).await?;
            }
        }
        Ok(())
    }
}

impl EventDetails {
    async fn load(
        db: &mut SqliteConnection,
        id: EventId,
        date: Option<Date>,
    ) -> sqlx::Result<Self> {
        let key = date_key(date);
        let event = sqlx::query!(
            r#"SELECT deleted_at IS NOT NULL OR cancelled_at IS NOT NULL AS "cancelled!: bool",
                      schedule AS "schedule: types::Json<Schedule>",
                      location AS "location: Location", changes AS "changes?: types::Json<Changes>"
               FROM events
               LEFT JOIN event_exceptions ON event_id = id AND date = ?
               WHERE id = ?"#,
            key,
            id
        )
        .fetch_one(db)
        .await?;
        let types::Json(changes) = event.changes.unwrap_or_default();
        Ok(Self {
            cancelled: event.cancelled,
            schedule: match date {
                None => event.schedule.0,
                Some(date) => changes
                    .span
                    .unwrap_or_else(|| event.schedule.span().starting_on(date))
                    .into(),
            },
            location: changes.location.unwrap_or(event.location),
        })
    }
}

async fn audience(
    db: &mut SqliteConnection,
    project_id: ProjectId,
    id: EventId,
    date: Option<Date>,
) -> sqlx::Result<Vec<UserId>> {
    let Some(date) = date else {
        return sqlx::query_scalar!(
            r#"SELECT user_id AS "user_id: UserId" FROM project_members
               WHERE project_id = ?1 AND (
                 EXISTS(SELECT 1 FROM events WHERE id = ?2 AND for_everyone)
                 OR EXISTS(
                   SELECT 1 FROM event_exceptions
                   WHERE event_id = ?2 AND for_everyone AND date >= date('now', '-1 day')
                 )
                 OR EXISTS(
                   SELECT 1 FROM event_participants
                   WHERE event_id = ?2 AND event_participants.user_id = project_members.user_id
                     AND (date = '' OR date >= date('now', '-1 day'))
                 )
               )"#,
            project_id,
            id
        )
        .fetch_all(db)
        .await;
    };
    let members = member_ids(&mut *db, project_id).await?;
    let mut audience = Vec::new();
    for user_id in members {
        if is_for(&mut *db, id, &date.to_string(), user_id).await? {
            audience.push(user_id);
        }
    }
    Ok(audience)
}

pub async fn record_answer(
    db: &mut SqliteConnection,
    project_id: ProjectId,
    id: EventId,
    date: &str,
    answered_by: UserId,
    answer: Option<Answer>,
) -> anyhow::Result<()> {
    let creator = sqlx::query_scalar!(
        r#"SELECT created_by AS "created_by: UserId" FROM events WHERE id = ?"#,
        id
    )
    .fetch_one(&mut *db)
    .await?;
    let Some(creator) = creator.filter(|creator| *creator != answered_by) else {
        return Ok(());
    };
    let subject = Subject {
        project_id,
        item_id: id.into(),
        date: date.to_owned(),
        caused_by: answered_by,
    };
    let unread = subject
        .take_unread(db, creator, "eventAnswered", Some(answered_by))
        .await?;
    if answer.is_none() && unread.is_some() {
        return Ok(());
    }
    let title = load_title(db, id, date).await?;
    subject
        .tell(db, creator, EventNews::Answered { title, answer })
        .await
}

async fn load_title(db: &mut SqliteConnection, id: EventId, date: &str) -> sqlx::Result<Title> {
    sqlx::query_scalar!(
        r#"SELECT coalesce(changes ->> '$.title', title) AS "title!: Title"
           FROM events LEFT JOIN event_exceptions ON event_id = id AND date = ?
           WHERE id = ?"#,
        date,
        id
    )
    .fetch_one(db)
    .await
}
