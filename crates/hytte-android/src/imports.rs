use hytte_client::{Draft, EventRequest, own_zone};
use jiff::civil::DateTime;

use crate::hytte::Hytte;

#[derive(uniffi::Object)]
pub struct Import(hytte_client::Import);

#[uniffi::export]
impl Import {
    #[uniffi::constructor]
    #[must_use]
    pub fn from_files(files: &[String]) -> Self {
        Self(hytte_client::Import::from_files(files, &own_zone()))
    }

    #[uniffi::constructor]
    #[must_use]
    pub fn from_request(request: EventRequest, now: DateTime) -> Self {
        Self(request.into_import(now, &own_zone()))
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.events.is_empty()
    }

    #[must_use]
    pub const fn is_complete(&self) -> bool {
        self.0.is_complete
    }
}

#[uniffi::export]
impl Hytte {
    #[must_use]
    pub fn imported_drafts(&self, import: &Import) -> Option<Vec<Draft>> {
        let calendar = self.client.state().copy.default_calendar()?;
        let (events, zone) = (import.0.events.iter(), own_zone());
        Some(
            events
                .map(|event| Draft::imported(event, calendar.id, &zone))
                .collect(),
        )
    }
}
