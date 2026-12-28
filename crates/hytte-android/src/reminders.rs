use hytte_client::types::{Color, Language};
use hytte_client::{DueReminder, OccurrenceId, own_zone};
use hytte_texts::Phrases;
use jiff::Timestamp;
use jiff::civil::Date;

use crate::failure::{Failure, Result};
use crate::hytte::Hytte;
use crate::views::shown_color;

#[derive(uniffi::Record)]
pub struct TakenReminders {
    pub due: Vec<ReminderView>,
    pub next_millis: Option<i64>,
}

#[derive(uniffi::Record)]
pub struct ReminderView {
    pub occurrence: OccurrenceId,
    pub link: String,
    pub title: String,
    pub details: String,
    pub color: Color,
    pub start_millis: i64,
}

#[uniffi::export]
#[must_use]
pub fn event_link(id: OccurrenceId) -> String {
    id.link()
}

#[uniffi::export]
impl Hytte {
    pub fn choose_reminders(&self, are_on: bool) -> Result<()> {
        self.change_preferences(|preferences| preferences.reminders = are_on)
    }

    pub fn take_reminders(&self, language: Language) -> Result<TakenReminders> {
        let (now, zone) = (Timestamp::now(), own_zone());
        let phrases = Phrases::new(language);
        let today = zone.local(now).date();
        let due = self.client.take_due_reminders(now, &zone);
        let due = due.map_err(Failure::new)?;
        let next = self.client.next_reminder(now, &zone);
        let next = next.map_err(Failure::new)?;
        Ok(TakenReminders {
            due: due
                .iter()
                .map(|reminder| reminder_view(reminder, today, phrases))
                .collect(),
            next_millis: next.map(Timestamp::as_millisecond),
        })
    }
}

fn reminder_view(reminder: &DueReminder, today: Date, phrases: Phrases) -> ReminderView {
    let id = reminder.occurrence.id();
    ReminderView {
        occurrence: id,
        link: id.link(),
        title: phrases.title(&reminder.occurrence).to_owned(),
        details: phrases.reminder_details(reminder, today),
        color: shown_color(&reminder.occurrence.source.calendar),
        start_millis: reminder.start.as_millisecond(),
    }
}
