use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool, types};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::projects::ProjectId;
use crate::users::{Name, UserId};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct NewsId(Uuid);

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct News<C> {
    id: NewsId,
    project_id: ProjectId,
    item_id: Uuid,
    #[schema(format = Date)]
    date: Option<String>,
    caused_by: Option<Name>,
    #[schema(value_type = C)]
    content: types::Json<C>,
    created_at: i64,
    read: bool,
}

pub struct Subject {
    pub project_id: ProjectId,
    pub item_id: Uuid,
    pub date: String,
    pub caused_by: UserId,
}

impl Subject {
    pub async fn tell(
        &self,
        db: &mut SqliteConnection,
        user_id: UserId,
        content: impl Serialize,
    ) -> anyhow::Result<()> {
        let id = NewsId(Uuid::now_v7());
        let content = types::Json(serde_json::to_value(content)?);
        sqlx::query!(
            "INSERT INTO news (id, user_id, project_id, item_id, date, caused_by, content)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
            id,
            user_id,
            self.project_id,
            self.item_id,
            self.date,
            self.caused_by,
            content
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn take_unread(
        &self,
        db: &mut SqliteConnection,
        user_id: UserId,
        kind: &str,
        caused_by: Option<UserId>,
    ) -> sqlx::Result<Option<Value>> {
        let content = sqlx::query_scalar!(
            r#"DELETE FROM news
               WHERE user_id = ?1 AND item_id = ?2 AND date = ?3 AND read_at IS NULL
                 AND content ->> '$.kind' = ?4 AND (?5 IS NULL OR caused_by = ?5)
               RETURNING content AS "content: types::Json<Value>""#,
            user_id,
            self.item_id,
            self.date,
            kind,
            caused_by
        )
        .fetch_optional(db)
        .await?;
        Ok(content.map(|types::Json(content)| content))
    }
}

pub async fn list<C: DeserializeOwned + Send + Unpin + 'static>(
    db: impl SqliteExecutor<'_>,
    user_id: UserId,
) -> sqlx::Result<Vec<News<C>>> {
    sqlx::query_as!(
        News,
        r#"SELECT news.id AS "id: NewsId", project_id AS "project_id: ProjectId",
                  item_id AS "item_id: Uuid", nullif(date, '') AS "date: String",
                  name AS "caused_by?: Name", content AS "content: types::Json<C>",
                  news.created_at, read_at IS NOT NULL AS "read!: bool"
           FROM news
           JOIN project_members USING (project_id, user_id)
           LEFT JOIN users ON users.id = caused_by
           WHERE user_id = ? ORDER BY news.id DESC"#,
        user_id
    )
    .fetch_all(db)
    .await
}

pub async fn mark_read(db: &SqlitePool, user_id: UserId, until: NewsId) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE news SET read_at = unixepoch() WHERE user_id = ? AND id <= ? AND read_at IS NULL",
        user_id,
        until
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn purge_read(db: &SqlitePool) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM news WHERE read_at <= unixepoch('now', '-90 days')")
        .execute(db)
        .await?;
    Ok(())
}
