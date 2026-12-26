use hytte_core::{Date, Schedule};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool, types};
use uuid::Uuid;

use super::answers::Answer;
use super::audience::{date_key, is_for};
use super::exceptions::Changes;
use super::text::{Location, Title};
use super::{EventId, yesterday};
use crate::projects::ProjectId;
use crate::users::{Name, UserId};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct NewsId(Uuid);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct News {
    id: NewsId,
    event_id: EventId,
    project_id: ProjectId,
    date: Option<String>,
    title: Title,
    caused_by: Option<Name>,
    content: types::Json<Content>,
    created_at: i64,
    read: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Content {
    Changed {
        before: Box<Details>,
        after: Box<Details>,
    },
    Answered {
        answer: Option<Answer>,
    },
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Details {
    cancelled: bool,
    schedule: Schedule,
    location: Location,
}

pub async fn list_news(db: impl SqliteExecutor<'_>, user_id: UserId) -> sqlx::Result<Vec<News>> {
    sqlx::query_as!(
        News,
        r#"SELECT news.id AS "id: NewsId", event_id AS "event_id: EventId",
                  project_id AS "project_id: ProjectId", nullif(date, '') AS "date: String",
                  coalesce(changes ->> '$.title', title) AS "title!: Title",
                  users.name AS "caused_by?: Name", content AS "content: types::Json<Content>",
                  news.created_at, read_at IS NOT NULL AS "read!: bool"
           FROM news
           JOIN events ON events.id = event_id
           JOIN calendars ON calendars.id = calendar_id
           JOIN project_members USING (project_id, user_id)
           LEFT JOIN event_exceptions USING (event_id, date)
           LEFT JOIN users ON users.id = caused_by
           WHERE user_id = ? ORDER BY news.id DESC"#,
        user_id
    )
    .fetch_all(db)
    .await
}

pub async fn mark_news_read(db: &SqlitePool, user_id: UserId, until: NewsId) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE news SET read_at = unixepoch() WHERE user_id = ? AND id <= ? AND read_at IS NULL",
        user_id,
        until
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn purge_read_news(db: &SqlitePool) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM news WHERE read_at <= unixepoch('now', '-90 days')")
        .execute(db)
        .await?;
    Ok(())
}

pub async fn move_from(
    db: &mut SqliteConnection,
    id: EventId,
    date: Date,
    new_id: EventId,
) -> sqlx::Result<()> {
    let date = date.to_string();
    sqlx::query!(
        "UPDATE news SET event_id = ? WHERE event_id = ? AND date >= ?",
        new_id,
        id,
        date
    )
    .execute(db)
    .await?;
    Ok(())
}

pub struct Watch {
    event_id: EventId,
    date: Option<Date>,
    before: Box<Details>,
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
            event_id,
            date,
            before: Box::new(Details::load(db, event_id, date).await?),
            audience: audience(db, project_id, event_id, date).await?,
        })
    }

    pub async fn finish(self, db: &mut SqliteConnection, caused_by: UserId) -> anyhow::Result<()> {
        let after = Box::new(Details::load(db, self.event_id, self.date).await?);
        let yesterday = yesterday(&mut *db).await?;
        let over = self.before.schedule.is_over(yesterday) && after.schedule.is_over(yesterday);
        if self.before == after || over {
            return Ok(());
        }
        let date = date_key(self.date);
        for user_id in self.audience {
            if user_id == caused_by {
                continue;
            }
            let unread = sqlx::query_scalar!(
                r#"DELETE FROM news
                   WHERE user_id = ? AND event_id = ? AND date = ? AND read_at IS NULL
                     AND content ->> '$.kind' = 'changed'
                   RETURNING content AS "content: types::Json<Content>""#,
                user_id,
                self.event_id,
                date
            )
            .fetch_optional(&mut *db)
            .await?;
            let before = match unread {
                Some(types::Json(Content::Changed { before, .. })) => before,
                _ => self.before.clone(),
            };
            if before != after {
                let content = Content::Changed {
                    before,
                    after: after.clone(),
                };
                insert(db, user_id, self.event_id, &date, caused_by, content).await?;
            }
        }
        Ok(())
    }
}

impl Details {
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
    let members = sqlx::query_scalar!(
        r#"SELECT user_id AS "user_id: UserId" FROM project_members WHERE project_id = ?"#,
        project_id
    )
    .fetch_all(&mut *db)
    .await?;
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
    id: EventId,
    date: &str,
    answered_by: UserId,
    answer: Option<Answer>,
) -> sqlx::Result<()> {
    let creator = sqlx::query_scalar!(
        r#"SELECT created_by AS "created_by: UserId" FROM events WHERE id = ?"#,
        id
    )
    .fetch_one(&mut *db)
    .await?;
    let Some(creator) = creator.filter(|creator| *creator != answered_by) else {
        return Ok(());
    };
    let unread = sqlx::query!(
        "DELETE FROM news
         WHERE user_id = ? AND event_id = ? AND date = ? AND caused_by = ? AND read_at IS NULL
           AND content ->> '$.kind' = 'answered'",
        creator,
        id,
        date,
        answered_by
    )
    .execute(&mut *db)
    .await?;
    if answer.is_none() && unread.rows_affected() > 0 {
        return Ok(());
    }
    insert(
        db,
        creator,
        id,
        date,
        answered_by,
        Content::Answered { answer },
    )
    .await
}

async fn insert(
    db: &mut SqliteConnection,
    user_id: UserId,
    event_id: EventId,
    date: &str,
    caused_by: UserId,
    content: Content,
) -> sqlx::Result<()> {
    let id = NewsId(Uuid::now_v7());
    let content = types::Json(content);
    sqlx::query!(
        "INSERT INTO news (id, user_id, event_id, date, caused_by, content)
         VALUES (?, ?, ?, ?, ?, ?)",
        id,
        user_id,
        event_id,
        date,
        caused_by,
        content
    )
    .execute(db)
    .await?;
    Ok(())
}
