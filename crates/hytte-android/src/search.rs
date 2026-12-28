use std::collections::HashMap;
use std::sync::Arc;

use hytte_client::types::{Language, Member, ProjectId};
use hytte_client::{Filters, Found, KnownPerson, LocalCopy, Occurrence, Query, Search, own_zone};
use hytte_texts::Phrases;
use jiff::civil::DateTime;

use crate::hytte::Hytte;
use crate::views::{self, Tile, counted};

#[derive(uniffi::Object)]
pub struct EventSearch {
    index: Search,
    copy: Arc<LocalCopy>,
    members: HashMap<ProjectId, Vec<Member>>,
    own_email: String,
    phrases: Phrases,
}

#[derive(uniffi::Record)]
pub struct FoundView {
    pub upcoming: Vec<Tile>,
    pub past: Vec<Tile>,
    pub count: u32,
}

#[uniffi::export]
#[must_use]
pub fn count_filters(filters: &Filters) -> u32 {
    counted(filters.count())
}

#[uniffi::export]
impl Hytte {
    #[must_use]
    pub fn search(
        &self,
        members: HashMap<ProjectId, Vec<Member>>,
        language: Language,
    ) -> EventSearch {
        let state = self.client.state();
        let phrases = Phrases::new(language);
        let own_email = state.user().map(|user| user.email.to_string());
        EventSearch {
            index: Search::new(state.copy.projects.clone(), phrases.texts.projects.personal),
            own_email: own_email.unwrap_or_default(),
            copy: state.copy,
            members,
            phrases,
        }
    }
}

#[uniffi::export]
impl EventSearch {
    #[must_use]
    pub fn people(&self) -> Vec<KnownPerson> {
        self.copy.known_people(&self.members)
    }

    #[must_use]
    pub fn find(
        &self,
        text: &str,
        filters: &Filters,
        now: DateTime,
        limit: u32,
    ) -> Option<FoundView> {
        let found = self.index.find(&Query {
            text,
            filters,
            own_email: &self.own_email,
            members: &self.members,
            now,
            zone: &own_zone(),
        })?;
        let Found { upcoming, past } = found;
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let tiles = |found: &[Occurrence], limit| {
            let found = found.iter().take(limit);
            found
                .map(|found| views::tile(found, self.phrases))
                .collect()
        };
        Some(FoundView {
            upcoming: tiles(&upcoming, limit),
            past: tiles(&past, limit.saturating_sub(upcoming.len())),
            count: counted(upcoming.len() + past.len()),
        })
    }
}
