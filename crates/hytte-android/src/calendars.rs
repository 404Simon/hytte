use hytte_client::Deleted;
use hytte_client::types::{CalendarDetails, CalendarId, Color, Preferences, ProjectId};

use crate::failure::{Failure, Result};
use crate::hytte::Hytte;
use crate::projects::list;

#[uniffi::export]
#[must_use]
pub fn usual_color() -> Color {
    hytte_client::usual_color()
}

#[uniffi::export]
#[must_use]
pub fn offered_colors(current: &Color) -> Vec<Color> {
    hytte_client::offered_colors(current)
}

#[uniffi::export(async_runtime = "tokio")]
impl Hytte {
    pub async fn create_calendar(
        &self,
        project: ProjectId,
        details: CalendarDetails,
        preferences: Preferences,
    ) -> Result<()> {
        let created = self.client.api().create_calendar(project, &details).await;
        let id = created.map_err(Failure::new)?.id;
        self.prefer(project, id, preferences).await
    }

    pub async fn change_calendar(
        &self,
        project: ProjectId,
        id: CalendarId,
        details: CalendarDetails,
    ) -> Result<()> {
        let api = self.client.api();
        let changed = api.change_calendar(project, id, &details).await;
        changed.map_err(Failure::new)
    }

    pub async fn prefer(
        &self,
        project: ProjectId,
        id: CalendarId,
        preferences: Preferences,
    ) -> Result<()> {
        let api = self.client.api();
        let saved = api.set_preferences(project, id, &preferences).await;
        saved.map_err(Failure::new)
    }

    pub async fn list_calendar(&self, id: CalendarId, is_listed: bool) -> Result<()> {
        self.arrange_sidebar(|copy| {
            let mut sidebar = copy.sidebar.clone();
            list(&mut sidebar.hidden_calendars, id, is_listed);
            sidebar
        })
        .await
    }

    pub async fn place_calendar(
        &self,
        project: ProjectId,
        id: CalendarId,
        position: u16,
    ) -> Result<()> {
        self.arrange_sidebar(|copy| copy.with_calendar_at(project, id, position.into()))
            .await
    }

    pub async fn delete_calendar(&self, project: ProjectId, id: CalendarId) -> Result<Deleted> {
        let deleted = self.client.api().delete_calendar(project, id).await;
        deleted.map_err(Failure::new)?;
        Ok(Deleted::Calendar(project, id))
    }
}
