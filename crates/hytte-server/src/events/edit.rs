use hytte_core::Date;
use sqlx::{SqliteConnection, SqlitePool, SqliteTransaction};

use super::news::Watch;
use super::{EventId, require_event, unsent};
use crate::changes::{Change, Live};
use crate::db::begin_write;
use crate::error::ApiError;
use crate::projects::{ProjectId, ProjectRole};
use crate::users::{User, UserId};

pub struct Edit {
    tx: SqliteTransaction<'static>,
    watch: Watch,
    edited_by: UserId,
    pub project_id: ProjectId,
}

impl Edit {
    pub async fn open(
        db: &SqlitePool,
        user: &User,
        id: EventId,
        date: Option<Date>,
    ) -> Result<Self, ApiError> {
        let mut tx = begin_write(db).await?;
        let project_id = require_event(&mut *tx, id, user, ProjectRole::Editor).await?;
        Self::start(tx, project_id, user, id, date).await
    }

    pub async fn start(
        mut tx: SqliteTransaction<'static>,
        project_id: ProjectId,
        user: &User,
        id: EventId,
        date: Option<Date>,
    ) -> Result<Self, ApiError> {
        Ok(Self {
            watch: Watch::start(&mut tx, project_id, id, date).await?,
            tx,
            edited_by: user.id,
            project_id,
        })
    }

    pub fn db(&mut self) -> &mut SqliteConnection {
        &mut self.tx
    }

    pub async fn save(mut self, live: &Live, changes: &[Change]) -> Result<(), ApiError> {
        self.watch.finish(&mut self.tx, self.edited_by).await?;
        for change in changes {
            unsent::mark(&mut self.tx, change.item_id()).await?;
        }
        live.commit(self.tx, changes).await?;
        Ok(())
    }
}
