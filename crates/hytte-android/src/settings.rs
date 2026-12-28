use hytte_client::types::{ChangePassword, ChangeProfile, Language, NewPassword};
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
