use std::collections::BTreeSet;

use sqlx::{SqliteConnection, SqliteTransaction};
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::projects::ProjectId;
use crate::users::UserId;

#[derive(Clone, Copy)]
pub struct Change {
    project_id: ProjectId,
    item_id: Uuid,
    removed: bool,
}

impl Change {
    pub fn updated(project_id: ProjectId, item_id: impl Into<Uuid>) -> Self {
        Self {
            project_id,
            item_id: item_id.into(),
            removed: false,
        }
    }

    pub fn removed(project_id: ProjectId, item_id: impl Into<Uuid>) -> Self {
        Self {
            project_id,
            item_id: item_id.into(),
            removed: true,
        }
    }

    pub const fn item_id(self) -> Uuid {
        self.item_id
    }

    async fn record(self, db: &mut SqliteConnection) -> sqlx::Result<()> {
        let revision = sqlx::query_scalar!(
            "UPDATE projects SET revision = revision + 1 WHERE id = ? RETURNING revision",
            self.project_id
        )
        .fetch_one(&mut *db)
        .await?;
        sqlx::query!(
            "INSERT OR REPLACE INTO item_revisions (project_id, item_id, revision, removed)
             VALUES (?, ?, ?, ?)",
            self.project_id,
            self.item_id,
            revision,
            self.removed
        )
        .execute(db)
        .await?;
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub enum Signal {
    Project(ProjectId),
    Projects(UserId),
    Inbox(UserId),
    Shutdown,
}

#[derive(Clone)]
pub struct Live(broadcast::Sender<Signal>);

impl Live {
    pub fn new() -> Self {
        Self(broadcast::Sender::new(256))
    }

    pub async fn commit(
        &self,
        mut tx: SqliteTransaction<'_>,
        changes: &[Change],
    ) -> sqlx::Result<()> {
        for change in changes {
            change.record(&mut tx).await?;
        }
        tx.commit().await?;
        let project_ids: BTreeSet<_> = changes.iter().map(|change| change.project_id).collect();
        for project_id in project_ids {
            self.project_changed(project_id);
        }
        Ok(())
    }

    pub fn project_changed(&self, project_id: ProjectId) {
        self.send(Signal::Project(project_id));
    }

    pub fn projects_changed(&self, user_ids: impl IntoIterator<Item = UserId>) {
        for user_id in user_ids {
            self.send(Signal::Projects(user_id));
        }
    }

    pub fn inbox_changed(&self, user_id: UserId) {
        self.send(Signal::Inbox(user_id));
    }

    pub fn inboxes_changed(&self, user_ids: impl IntoIterator<Item = UserId>) {
        for user_id in user_ids {
            self.inbox_changed(user_id);
        }
    }

    pub fn shut_down(&self) {
        self.send(Signal::Shutdown);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Signal> {
        self.0.subscribe()
    }

    fn send(&self, signal: Signal) {
        let _ = self.0.send(signal);
    }
}
