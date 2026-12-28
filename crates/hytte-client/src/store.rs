use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use hytte_api::{SyncedEvent, User};
use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::copy::{Event, LocalCopy, Project};
use crate::error::{Error, Result};
use crate::headers::Headers;
use crate::preferences::DevicePreferences;
use crate::server::ServerAddress;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const ACCOUNT_TABLES: &str = "
    CREATE TABLE IF NOT EXISTS session (
        only_one INTEGER PRIMARY KEY CHECK (only_one = 1),
        server TEXT NOT NULL,
        token TEXT NOT NULL,
        user TEXT NOT NULL,
        headers TEXT NOT NULL
    ) STRICT;
    CREATE TABLE IF NOT EXISTS preferences (
        only_one INTEGER PRIMARY KEY CHECK (only_one = 1),
        content TEXT NOT NULL
    ) STRICT;
    CREATE TABLE IF NOT EXISTS copy_version (
        only_one INTEGER PRIMARY KEY CHECK (only_one = 1),
        version TEXT NOT NULL
    ) STRICT;
    CREATE TABLE IF NOT EXISTS reminders (
        only_one INTEGER PRIMARY KEY CHECK (only_one = 1),
        shown_until INTEGER NOT NULL
    ) STRICT;
";

const COPY_TABLES: &str = "
    DROP TABLE IF EXISTS account;
    DROP TABLE IF EXISTS events;
    DROP TABLE IF EXISTS projects;
    CREATE TABLE account (
        only_one INTEGER PRIMARY KEY CHECK (only_one = 1),
        inbox TEXT NOT NULL,
        sidebar TEXT NOT NULL
    ) STRICT;
    CREATE TABLE projects (
        id TEXT PRIMARY KEY,
        details TEXT NOT NULL,
        calendars TEXT NOT NULL
    ) STRICT;
    CREATE TABLE events (
        project_id TEXT NOT NULL REFERENCES projects ON DELETE CASCADE,
        id TEXT NOT NULL,
        content TEXT NOT NULL,
        PRIMARY KEY (project_id, id)
    ) STRICT, WITHOUT ROWID;
";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub server: ServerAddress,
    pub(crate) headers: Headers,
    pub(crate) token: String,
    pub user: User,
}

pub struct Store(Connection);

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        Self::prepare(Connection::open(path)?)
    }

    fn prepare(mut db: Connection) -> Result<Self> {
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.pragma_update(None, "foreign_keys", true)?;
        let tx = db.transaction()?;
        tx.execute_batch(ACCOUNT_TABLES)?;
        if !tx.column_exists(None, "session", "headers")? {
            tx.execute_batch("ALTER TABLE session ADD headers TEXT NOT NULL DEFAULT '{}'")?;
        }
        let copied_by: Option<String> = tx
            .query_row("SELECT version FROM copy_version", [], |row| row.get(0))
            .optional()?;
        if copied_by.as_deref() != Some(VERSION) {
            tx.execute_batch(COPY_TABLES)?;
            tx.execute(
                "INSERT OR REPLACE INTO copy_version VALUES (1, ?)",
                [VERSION],
            )?;
        }
        tx.commit()?;
        Ok(Self(db))
    }

    pub fn session(&self) -> Result<Option<Session>> {
        let row: Option<(String, String, String, String)> = self
            .0
            .query_row(
                "SELECT server, token, user, headers FROM session",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;
        let Some((server, token, user, headers)) = row else {
            return Ok(None);
        };
        Ok(Some(Session {
            server: server.parse().map_err(|_| Error::LoggedOut)?,
            headers: read(&headers)?,
            token,
            user: read(&user)?,
        }))
    }

    pub fn load(&self) -> Result<LocalCopy> {
        let account: Option<(String, String)> = self
            .0
            .query_row("SELECT inbox, sidebar FROM account", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()?;
        let Some((inbox, sidebar)) = account else {
            return Ok(LocalCopy::default());
        };
        Ok(LocalCopy {
            projects: self.projects()?,
            inbox: read(&inbox)?,
            sidebar: read(&sidebar)?,
        })
    }

    fn projects(&self) -> Result<Vec<Arc<Project>>> {
        let mut projects = self
            .0
            .prepare("SELECT id, details, calendars FROM projects")?;
        let mut events = self
            .0
            .prepare("SELECT content FROM events WHERE project_id = ?")?;
        projects
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .map(|row| {
                let (id, details, calendars): (String, String, String) = row?;
                let events = events
                    .query_map([id], |row| row.get::<_, String>(0))?
                    .map(|content| Ok(Arc::new(read::<SyncedEvent>(&content?)?.into())))
                    .collect::<Result<_>>()?;
                Ok(Arc::new(Project {
                    details: read(&details)?,
                    calendars: read(&calendars)?,
                    events,
                }))
            })
            .collect()
    }

    pub fn start_session(&mut self, session: &Session) -> Result<()> {
        let tx = self.0.transaction()?;
        clear_copy(&tx)?;
        tx.execute(
            "INSERT OR REPLACE INTO session VALUES (1, ?, ?, ?, ?)",
            params![
                session.server.to_string(),
                session.token,
                written(&session.user)?,
                written(&session.headers)?
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn end_session(&mut self, session: &Session) -> Result<()> {
        let tx = self.0.transaction()?;
        if tx.execute("DELETE FROM session WHERE token = ?", [&session.token])? > 0 {
            clear_copy(&tx)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn save(
        &mut self,
        session: &Session,
        previous: &LocalCopy,
        next: &LocalCopy,
    ) -> Result<()> {
        let tx = self.0.transaction()?;
        let is_current = tx.execute(
            "UPDATE session SET user = ? WHERE token = ?",
            params![written(&session.user)?, session.token],
        )? > 0;
        if !is_current {
            return Ok(());
        }
        tx.execute(
            "INSERT OR REPLACE INTO account VALUES (1, ?, ?)",
            params![written(&next.inbox)?, written(&next.sidebar)?],
        )?;
        for project in &next.projects {
            let known = previous.project(project.id());
            if known.is_none_or(|known| !Arc::ptr_eq(known, project)) {
                save_project(&tx, known.map(AsRef::as_ref), project)?;
            }
        }
        for project in &previous.projects {
            if next.project(project.id()).is_none() {
                tx.execute(
                    "DELETE FROM projects WHERE id = ?",
                    [project.id().to_string()],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn preferences(&self) -> Result<DevicePreferences> {
        let content: Option<String> = self
            .0
            .query_row("SELECT content FROM preferences", [], |row| row.get(0))
            .optional()?;
        content.map_or_else(
            || Ok(DevicePreferences::default()),
            |content| read(&content),
        )
    }

    pub fn save_preferences(&self, preferences: &DevicePreferences) -> Result<()> {
        self.0.execute(
            "INSERT OR REPLACE INTO preferences VALUES (1, ?)",
            [written(preferences)?],
        )?;
        Ok(())
    }

    pub fn reminders_shown(&mut self, until: Timestamp) -> Result<Option<Timestamp>> {
        let tx = self.0.transaction()?;
        let before: Option<i64> = tx
            .query_row("SELECT shown_until FROM reminders", [], |row| row.get(0))
            .optional()?;
        tx.execute(
            "INSERT OR REPLACE INTO reminders VALUES (1, ?)",
            [until.as_second()],
        )?;
        tx.commit()?;
        Ok(before.and_then(|second| Timestamp::from_second(second).ok()))
    }
}

fn clear_copy(tx: &Transaction<'_>) -> Result<()> {
    tx.execute_batch("DELETE FROM projects; DELETE FROM account;")?;
    Ok(())
}

fn save_project(tx: &Transaction<'_>, known: Option<&Project>, project: &Project) -> Result<()> {
    let id = project.id().to_string();
    tx.execute(
        "INSERT INTO projects VALUES (?, ?, ?)
         ON CONFLICT DO UPDATE SET details = excluded.details, calendars = excluded.calendars",
        params![id, written(&project.details)?, written(&project.calendars)?],
    )?;
    let known = known.map_or(&[][..], |known| &known.events);
    let mut insert = tx.prepare("INSERT OR REPLACE INTO events VALUES (?, ?, ?)")?;
    for event in changed(known, &project.events) {
        let event_id = event.data.id.to_string();
        insert.execute(params![id, event_id, written(&event.data)?])?;
    }
    let mut delete = tx.prepare("DELETE FROM events WHERE project_id = ? AND id = ?")?;
    for event in removed(known, &project.events) {
        delete.execute(params![id, event.data.id.to_string()])?;
    }
    Ok(())
}

fn changed<'a>(known: &[Arc<Event>], next: &'a [Arc<Event>]) -> impl Iterator<Item = &'a Event> {
    let known: HashSet<_> = known.iter().map(Arc::as_ptr).collect();
    next.iter()
        .filter(move |event| !known.contains(&Arc::as_ptr(event)))
        .map(AsRef::as_ref)
}

fn removed<'a>(known: &'a [Arc<Event>], next: &[Arc<Event>]) -> impl Iterator<Item = &'a Event> {
    let kept: HashSet<_> = next.iter().map(|event| event.data.id).collect();
    known
        .iter()
        .filter(move |event| !kept.contains(&event.data.id))
        .map(AsRef::as_ref)
}

fn read<T: DeserializeOwned>(json: &str) -> Result<T> {
    serde_json::from_str(json).map_err(Error::Unreadable)
}

fn written(value: &impl Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(Error::Unreadable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_without_headers_survives_the_update() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            r#"
            CREATE TABLE session (
                only_one INTEGER PRIMARY KEY CHECK (only_one = 1),
                server TEXT NOT NULL,
                token TEXT NOT NULL,
                user TEXT NOT NULL
            ) STRICT;
            INSERT INTO session VALUES (1, 'https://hytte.example.org', 'token', '{
                "id": "01a2bd49-0000-7000-8000-000000000001", "name": "Ada",
                "email": "ada@example.org", "language": "en", "role": "admin"
            }');
            "#,
        )
        .unwrap();

        let session = Store::prepare(db).unwrap().session().unwrap().unwrap();

        assert_eq!(session.token, "token");
        assert_eq!(session.headers, Headers::default());
    }
}
