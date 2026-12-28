use hytte_client::Destination;
use hytte_client::types::{AccountId, AddCalendar, FinishLogin, GoogleCalendar, GoogleOverview};

use crate::failure::{Failure, Result};
use crate::hytte::Hytte;

const RETURN_PATH: &str = "/connect-google";

#[uniffi::export]
#[must_use]
pub fn destination_of(link: &str) -> Option<Destination> {
    link.parse().ok()
}

#[uniffi::export(async_runtime = "tokio")]
impl Hytte {
    pub async fn google(&self) -> Result<GoogleOverview> {
        self.client.api().google().await.map_err(Failure::new)
    }

    pub async fn start_google_login(&self) -> Result<Option<String>> {
        let Some(session) = self.client.state().session else {
            return Ok(None);
        };
        let redirect = session.server.page(RETURN_PATH);
        let started = self.client.api().start_google_login(redirect).await;
        Ok(Some(started.map_err(Failure::new)?.url))
    }

    pub async fn finish_google_login(&self, login: FinishLogin) -> Result<AccountId> {
        let connected = self.client.api().finish_google_login(&login).await;
        Ok(connected.map_err(Failure::new)?.id)
    }

    pub async fn disconnect_google(&self, id: AccountId) -> Result<()> {
        let disconnected = self.client.api().disconnect_google(id).await;
        disconnected.map_err(Failure::new)
    }

    pub async fn google_calendars(&self, id: AccountId) -> Result<Vec<GoogleCalendar>> {
        let calendars = self.client.api().google_calendars(id).await;
        calendars.map_err(Failure::new)
    }

    pub async fn add_google_calendar(&self, id: AccountId, calendar_id: String) -> Result<()> {
        let calendar = AddCalendar { calendar_id };
        let added = self.client.api().add_google_calendar(id, &calendar).await;
        added.map(drop).map_err(Failure::new)
    }
}
