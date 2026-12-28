use std::sync::Arc;

use hytte_client::core::Range;
use hytte_client::types::{Email, Language, LoginRequest, Member, ProjectId};
use hytte_client::{Client, OccurrenceId, ServerAddress, State, own_zone};
use hytte_texts::Phrases;
use jiff::ToSpan;
use jiff::civil::Date;
use tokio::sync::{Mutex, watch};

use crate::failure::{Failure, Result};
use crate::views::{self, EventView, Overview, Tile};

#[derive(uniffi::Object)]
pub struct Hytte {
    client: Arc<Client>,
}

#[derive(uniffi::Object)]
pub struct Changes(Mutex<watch::Receiver<State>>);

#[uniffi::export]
impl Hytte {
    #[uniffi::constructor]
    pub fn open(database: &str) -> Result<Self> {
        let client = Client::open(database.as_ref()).map_err(Failure::new)?;
        Ok(Self {
            client: Arc::new(client),
        })
    }

    #[must_use]
    pub fn overview(&self, language: Language) -> Overview {
        views::overview(&self.client.state(), Phrases::new(language))
    }

    #[must_use]
    pub fn changes(&self) -> Changes {
        Changes(Mutex::new(self.client.subscribe()))
    }

    pub fn tiles(&self, first: Date, days: i32, language: Language) -> Result<Vec<Tile>> {
        let zone = own_zone();
        let range = Range::new(first, first + days.days(), zone.clone()).map_err(Failure::new)?;
        let state = self.client.state();
        let occurrences = state.copy.occurrences(&state.preferences, &range, &zone);
        let phrases = Phrases::new(language);
        Ok(occurrences
            .iter()
            .map(|occurrence| views::tile(occurrence, phrases))
            .collect())
    }

    #[must_use]
    pub fn event(
        &self,
        id: OccurrenceId,
        members: &[Member],
        language: Language,
    ) -> Option<EventView> {
        let state = self.client.state();
        let occurrence = state.copy.occurrence(id, &own_zone())?;
        let user = state.user()?;
        Some(views::event(
            &occurrence,
            members,
            user.id,
            Phrases::new(language),
        ))
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl Hytte {
    pub async fn log_in(
        &self,
        server: &ServerAddress,
        email: Email,
        password: String,
    ) -> Result<()> {
        let request = LoginRequest { email, password };
        let login = self.client.log_in(server.clone(), &request).await;
        login.map_err(Failure::new)
    }

    pub async fn log_out(&self) -> Result<()> {
        self.client.log_out().await.map_err(Failure::new)
    }

    pub async fn sync(&self) -> Result<()> {
        self.client.sync().await.map_err(Failure::new)
    }

    pub async fn keep_synced(&self) {
        self.client.keep_synced().await;
    }

    pub async fn members(&self, project: ProjectId) -> Result<Vec<Member>> {
        let members = self.client.api().members(project).await;
        members.map_err(Failure::new)
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl Changes {
    pub async fn next(&self) -> bool {
        self.0.lock().await.changed().await.is_ok()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use jiff::civil::date;

    use super::*;

    #[tokio::test]
    async fn a_server_out_of_reach_is_explained() {
        let folder = tempfile::tempdir().unwrap();
        let database = folder.path().join("hytte.db");
        let hytte = Hytte::open(database.to_str().unwrap()).unwrap();
        let server = "http://127.0.0.1:1".parse().unwrap();
        let login = hytte.log_in(&server, Email("ada@example.org".to_owned()), String::new());

        let failure = login.await.unwrap_err();
        let texts = hytte_texts::texts_in(Language::De);
        assert_eq!(
            failure.explain(Language::De, &HashMap::new()),
            texts.errors.offline
        );
        assert!(hytte.overview(Language::De).user.is_none());
        let tiles = hytte.tiles(date(2026, 3, 1), 31, Language::De).unwrap();
        assert!(tiles.is_empty());
    }
}
