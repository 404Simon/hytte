use hytte_client::types::{
    CalendarId, ChangePassword, ChangeProfile, Language, NewPassword, ProjectId,
};
use hytte_client::{DevicePreferences, Theme};

use crate::failure::{Failure, Result};
use crate::hytte::Hytte;

impl Hytte {
    pub(crate) fn change_preferences(
        &self,
        change: impl FnOnce(&mut DevicePreferences),
    ) -> Result<()> {
        let mut preferences = DevicePreferences::clone(&self.client.state().preferences);
        change(&mut preferences);
        let saved = self.client.save_preferences(preferences);
        saved.map_err(Failure::new)
    }
}

#[uniffi::export]
impl Hytte {
    pub fn choose_theme(&self, theme: Theme) -> Result<()> {
        self.change_preferences(|preferences| preferences.theme = theme)
    }

    pub fn show_calendars(&self, ids: Vec<CalendarId>, are_shown: bool) -> Result<()> {
        self.change_preferences(|preferences| preferences.show(ids, are_shown))
    }

    pub fn toggle_only_calendar(&self, id: CalendarId, was_shown: bool) -> Result<()> {
        let copy = self.client.state().copy;
        self.change_preferences(|preferences| {
            preferences.show([id], was_shown);
            preferences.toggle_only(&copy, id);
        })
    }

    pub fn toggle_folded(&self, project: ProjectId) -> Result<()> {
        self.change_preferences(|preferences| preferences.toggle_folded(project))
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl Hytte {
    pub async fn choose_language(&self, language: Language) -> Result<()> {
        let api = self.client.api();
        let changed = api.change_profile(&ChangeProfile { language }).await;
        changed.map_err(Failure::new)
    }

    pub async fn change_password(&self, current: String, new: String) -> Result<()> {
        let change = ChangePassword {
            current_password: current,
            new_password: NewPassword(new),
        };
        let changed = self.client.api().change_password(&change).await;
        changed.map_err(Failure::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folded_project_stays_folded_until_it_is_unfolded() {
        let folder = tempfile::tempdir().unwrap();
        let database = folder.path().join("hytte.db");
        let open = || Hytte::open(database.to_str().unwrap()).unwrap();
        let project = "00000000-0000-7000-8000-000000000001".parse().unwrap();

        open().toggle_folded(project).unwrap();
        let hytte = open();
        assert_eq!(hytte.overview(Language::En).folded_projects, [project]);
        hytte.toggle_folded(project).unwrap();
        assert_eq!(
            hytte.overview(Language::En).folded_projects,
            Vec::<ProjectId>::new()
        );
    }
}
