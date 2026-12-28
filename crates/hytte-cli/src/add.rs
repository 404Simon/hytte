use std::sync::Arc;

use anyhow::{Context, bail};
use hytte_client::core::{SentenceReader, Zone};
use hytte_client::types::CalendarId;
use hytte_client::{Draft, LocalCopy, next_hour};
use hytte_desktop_core::Daemon;
use hytte_texts::Phrases;
use jiff::civil::DateTime;

pub async fn add(
    daemon: &Arc<Daemon>,
    sentence: &str,
    calendar: Option<&str>,
    phrases: &Phrases,
    now: DateTime,
    zone: &Zone,
) -> anyhow::Result<()> {
    daemon.sync().await?;
    let calendar = calendar_named(&daemon.state().copy, calendar)?;
    let draft = draft_of(sentence, calendar, phrases, now)?;
    daemon.api().create(&draft, zone).await?;
    Ok(())
}

fn calendar_named(copy: &LocalCopy, name: Option<&str>) -> anyhow::Result<CalendarId> {
    let Some(name) = name else {
        let calendar = copy.default_calendar();
        return Ok(calendar
            .context("you have no calendar to add events to")?
            .id);
    };
    let projects = copy.editable_projects();
    let mut named = projects
        .iter()
        .flat_map(|project| &project.calendars)
        .filter(|calendar| calendar.name.to_lowercase() == name.to_lowercase());
    match (named.next(), named.next()) {
        (Some(calendar), None) => Ok(calendar.id),
        (None, _) => bail!("you have no calendar called {name} that you can edit"),
        (Some(_), Some(_)) => bail!("several calendars are called {name}"),
    }
}

fn draft_of(
    sentence: &str,
    calendar: CalendarId,
    phrases: &Phrases,
    now: DateTime,
) -> anyhow::Result<Draft> {
    let today = now.date();
    let read = SentenceReader::new(phrases.sentence_words())?.read(sentence, today, today);
    let mut draft = Draft::new(next_hour(today, now), true, calendar);
    if let Some(when) = read.when {
        draft.follow(when);
    }
    draft.title = read.title;
    Ok(draft)
}

#[cfg(test)]
mod tests {
    use hytte_client::types::Language;
    use jiff::civil::date;

    use super::*;

    fn typed(sentence: &str) -> Draft {
        let calendar = "0198c0de-0000-7000-8000-000000000001".parse().unwrap();
        let monday = date(2026, 3, 9).at(18, 20, 0, 0);
        draft_of(sentence, calendar, &Phrases::new(Language::En), monday).unwrap()
    }

    #[test]
    fn a_sentence_becomes_an_event() {
        let coffee = typed("Coffee with Mira fri 15:00");
        assert_eq!(coffee.title, "Coffee with Mira");
        assert!(!coffee.all_day);
        assert_eq!(coffee.start, date(2026, 3, 13).at(15, 0, 0, 0));

        let holiday = typed("Holiday tomorrow");
        assert!(holiday.all_day);
        assert_eq!(holiday.start.date(), date(2026, 3, 10));
    }
}
