use hytte_client::core::{Date, Repeat, RepeatEnd, Rule, Sentence, SentenceReader, When};
use hytte_client::types::{Answer, Email, EventId, Language, Reminders};
use hytte_client::{
    Deleted, Draft, Occurrence, OccurrenceId, Scope, USUAL_RULES, next_hour, own_zone,
    usual_reminders,
};
use hytte_texts::Phrases;
use jiff::civil::DateTime;

use crate::failure::{Failure, Result};
use crate::hytte::Hytte;
use crate::views::{self, ProjectView};

#[derive(uniffi::Object)]
pub struct TitleReader(Option<SentenceReader>);

#[uniffi::export]
impl TitleReader {
    #[uniffi::constructor]
    #[must_use]
    pub fn new(language: Language) -> Self {
        Self(SentenceReader::new(Phrases::new(language).sentence_words()).ok())
    }

    #[must_use]
    pub fn read(&self, text: &str, today: Date, usual_day: Date) -> Option<Sentence> {
        Some(self.0.as_ref()?.read(text, today, usual_day))
    }
}

#[uniffi::export]
#[must_use]
pub fn draft_following(mut draft: Draft, when: When) -> Draft {
    draft.follow(when);
    draft
}

#[uniffi::export]
#[must_use]
pub fn draft_starting(mut draft: Draft, start: DateTime) -> Draft {
    draft.move_to(start);
    draft
}

#[uniffi::export]
#[must_use]
pub fn draft_inviting(mut draft: Draft, email: &str) -> Draft {
    draft.add_guest(email);
    draft
}

#[uniffi::export]
#[must_use]
pub fn usual_rules() -> Vec<Rule> {
    USUAL_RULES
        .iter()
        .filter_map(|rule| rule.parse().ok())
        .collect()
}

#[uniffi::export]
#[must_use]
pub fn rule_text(rule: Rule, language: Language) -> String {
    let end = RepeatEnd::Never;
    Phrases::new(language).repeat(&Repeat { rule, end })
}

#[uniffi::export]
#[must_use]
pub fn offered_reminders(all_day: bool) -> Vec<i32> {
    usual_reminders(all_day).to_vec()
}

#[uniffi::export]
#[must_use]
pub fn reminder_text(minutes: i32, all_day: bool, language: Language) -> String {
    Phrases::new(language).reminder(minutes, all_day)
}

impl Hytte {
    fn occurrence(&self, id: OccurrenceId) -> Result<Occurrence> {
        let state = self.client.state();
        let occurrence = state.copy.occurrence(id, &own_zone());
        occurrence.ok_or_else(|| Failure::new(hytte_client::Error::Gone))
    }
}

#[uniffi::export]
impl Hytte {
    #[must_use]
    pub fn new_draft(&self, day: Date, start: Option<DateTime>, now: DateTime) -> Option<Draft> {
        let calendar = self.client.state().copy.default_calendar()?;
        let all_day = start.is_none();
        let start = start.unwrap_or_else(|| next_hour(day, now));
        Some(Draft::new(start, all_day, calendar.id))
    }

    pub fn draft_of(&self, id: OccurrenceId) -> Result<Draft> {
        Ok(Draft::of(&self.occurrence(id)?))
    }

    pub fn targets(
        &self,
        id: Option<OccurrenceId>,
        language: Language,
    ) -> Result<Vec<ProjectView>> {
        let occurrence = id.map(|id| self.occurrence(id)).transpose()?;
        let state = self.client.state();
        let targets = occurrence.map_or_else(
            || state.copy.editable_projects(),
            |occurrence| state.copy.targets_of(&occurrence),
        );
        Ok(views::projects(
            &targets,
            &state.copy,
            Phrases::new(language),
        ))
    }

    #[must_use]
    pub fn known_guests(&self) -> Vec<Email> {
        self.client
            .state()
            .copy
            .known_guests()
            .into_iter()
            .collect()
    }

    pub fn scopes_for(&self, id: OccurrenceId, changed: &Draft) -> Result<Vec<Scope>> {
        let occurrence = self.occurrence(id)?;
        Ok(occurrence.scopes_for(&Draft::of(&occurrence), changed))
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl Hytte {
    pub async fn create(&self, draft: Draft) -> Result<OccurrenceId> {
        let created = self.client.api().create(&draft, &own_zone()).await;
        let event = created.map_err(Failure::new)?;
        Ok(OccurrenceId {
            event,
            date: draft.start.date(),
        })
    }

    pub async fn change(
        &self,
        id: OccurrenceId,
        draft: Draft,
        scope: Scope,
    ) -> Result<OccurrenceId> {
        let occurrence = self.occurrence(id)?;
        let api = self.client.api();
        let changed = api.change(&occurrence, &draft, scope, &own_zone()).await;
        changed.map_err(Failure::new)
    }

    pub async fn delete(&self, id: OccurrenceId, scope: Scope) -> Result<Deleted> {
        let deleted = self.client.api().delete(id, scope).await;
        deleted.map_err(Failure::new)
    }

    pub async fn restore(&self, deleted: Deleted) -> Result<()> {
        let restored = self.client.api().restore(deleted).await;
        restored.map_err(Failure::new)
    }

    pub async fn answer(&self, event: EventId, date: Option<Date>, answer: Answer) -> Result<()> {
        let answered = self.client.api().answer(event, date, answer).await;
        answered.map_err(Failure::new)
    }

    pub async fn set_reminders(&self, event: EventId, minutes: Option<Vec<i32>>) -> Result<()> {
        let api = self.client.api();
        let saved = match minutes {
            Some(minutes) => api.set_reminders(event, &Reminders(minutes)).await,
            None => api.reset_reminders(event).await,
        };
        saved.map_err(Failure::new)
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn a_draft_follows_the_time_in_its_title() {
        let monday = date(2026, 12, 28);
        let reader = TitleReader::new(Language::De);
        let sentence = reader.read("Kaffee fr 15:00", monday, monday).unwrap();
        assert_eq!(sentence.title, "Kaffee");

        let calendar = "01a2bd49-d707-7145-ae38-b6923a16396b".parse().unwrap();
        let draft = Draft::new(monday.at(9, 0, 0, 0), true, calendar);
        let draft = draft_following(draft, sentence.when.unwrap());
        assert!(!draft.all_day);
        assert_eq!(draft.start, date(2027, 1, 1).at(15, 0, 0, 0));
        assert_eq!(draft.end, date(2027, 1, 1).at(16, 0, 0, 0));
    }
}
