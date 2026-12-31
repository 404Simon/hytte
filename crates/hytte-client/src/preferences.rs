use std::collections::BTreeSet;

use hytte_api::{CalendarId, ProjectId};
use serde::{Deserialize, Serialize};

use crate::copy::LocalCopy;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DevicePreferences {
    pub hidden_calendars: BTreeSet<CalendarId>,
    pub folded_projects: BTreeSet<ProjectId>,
    pub theme: Theme,
    pub reminders: bool,
    pub panels: Vec<Panel>,
}

impl Default for DevicePreferences {
    fn default() -> Self {
        Self {
            hidden_calendars: BTreeSet::new(),
            folded_projects: BTreeSet::new(),
            theme: Theme::System,
            reminders: true,
            panels: vec![Panel::Sidebar, Panel::Agenda],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Panel {
    Sidebar,
    Agenda,
}

impl DevicePreferences {
    #[must_use]
    pub fn shows(&self, id: CalendarId) -> bool {
        !self.hidden_calendars.contains(&id)
    }

    pub fn show(&mut self, calendars: impl IntoIterator<Item = CalendarId>, shown: bool) {
        for id in calendars {
            if shown {
                self.hidden_calendars.remove(&id);
            } else {
                self.hidden_calendars.insert(id);
            }
        }
    }

    pub fn toggle_folded(&mut self, id: ProjectId) {
        if !self.folded_projects.remove(&id) {
            self.folded_projects.insert(id);
        }
    }

    pub fn set_panel_open(&mut self, panel: Panel, is_open: bool) {
        self.panels.retain(|other| *other != panel);
        if is_open {
            self.panels.push(panel);
        }
    }

    pub fn toggle_only(&mut self, copy: &LocalCopy, id: CalendarId) {
        let others: Vec<_> = copy
            .listed_projects()
            .iter()
            .flat_map(|project| &project.calendars)
            .map(|calendar| calendar.id)
            .filter(|other| *other != id)
            .collect();
        let was_only_one = self.shows(id) && !others.iter().any(|other| self.shows(*other));
        self.show([id], true);
        self.show(others, was_only_one);
    }
}
