use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Write as _, stdout};

use clap::Args;
use hytte_client::core::{Date, InvalidRange, Range, Zone};
use hytte_client::{Filters, Occurrence, Query, Search, State};
use hytte_texts::Phrases;
use jiff::ToSpan;
use jiff::civil::DateTime;
use serde::Serialize;

const LOOK_AHEAD: i32 = 366;

#[derive(Clone, Copy, Args)]
pub struct Output {
    /// Print JSON for scripts
    #[arg(long)]
    json: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry<'a> {
    id: String,
    title: &'a str,
    location: &'a str,
    description: &'a str,
    project: &'a str,
    calendar: &'a str,
    all_day: bool,
    start: DateTime,
    end: DateTime,
}

pub fn agenda(
    state: &State,
    now: DateTime,
    days: i32,
    zone: &Zone,
) -> Result<Vec<Occurrence>, InvalidRange> {
    let today = now.date();
    let range = Range::new(today, today.saturating_add(days.days()), zone.clone())?;
    let mut occurrences = state.copy.occurrences(&state.preferences, &range, zone);
    occurrences.retain(|occurrence| occurrence.seen.end > now);
    occurrences.sort_by_key(|occurrence| occurrence.seen.first_day.max(today));
    Ok(occurrences)
}

pub fn next(state: &State, now: DateTime, zone: &Zone) -> Result<Option<Occurrence>, InvalidRange> {
    let coming = agenda(state, now, LOOK_AHEAD, zone)?;
    Ok(coming
        .into_iter()
        .filter(|occurrence| !occurrence.seen.all_day && occurrence.seen.start >= now)
        .min_by_key(|occurrence| occurrence.seen.start))
}

pub fn search(
    state: &State,
    text: &str,
    phrases: &Phrases,
    now: DateTime,
    zone: &Zone,
) -> Vec<Occurrence> {
    let search = Search::new(state.copy.projects.clone(), phrases.texts.projects.personal);
    let found = search.find(&Query {
        text,
        filters: &Filters::default(),
        own_email: state.user().map_or("", |user| &user.email),
        members: &HashMap::new(),
        now,
        zone,
    });
    found.map_or_else(Vec::new, |found| {
        found.upcoming.into_iter().chain(found.past).collect()
    })
}

pub fn print(
    occurrences: &[Occurrence],
    phrases: &Phrases,
    today: Date,
    Output { json }: Output,
) -> anyhow::Result<()> {
    let text = if json {
        let entries: Vec<_> = occurrences
            .iter()
            .map(|occurrence| entry(occurrence, phrases))
            .collect();
        serde_json::to_string_pretty(&entries)? + "\n"
    } else {
        by_day(occurrences, phrases, today)
    };
    stdout().write_all(text.as_bytes())?;
    Ok(())
}

fn entry<'a>(occurrence: &'a Occurrence, phrases: &Phrases) -> Entry<'a> {
    let Occurrence {
        source,
        seen,
        wording,
    } = occurrence;
    Entry {
        id: occurrence.id().to_string(),
        title: phrases.title(occurrence),
        location: &wording.location,
        description: &wording.description,
        project: phrases.project_name(&source.project),
        calendar: &source.calendar.name,
        all_day: seen.all_day,
        start: seen.start,
        end: seen.end,
    }
}

fn by_day(occurrences: &[Occurrence], phrases: &Phrases, today: Date) -> String {
    let mut text = String::new();
    let mut last_day = None;
    for occurrence in occurrences {
        let seen = &occurrence.seen;
        let day = if seen.last_day < today {
            seen.first_day
        } else {
            seen.first_day.max(today)
        };
        if last_day.replace(day) != Some(day) {
            let separator = if text.is_empty() { "" } else { "\n" };
            writeln!(text, "{separator}{}", heading(day, phrases, today))
                .expect("a string accepts every write");
        }
        let place = match occurrence.wording.location.as_str() {
            "" => String::new(),
            location => format!(" · {location}"),
        };
        writeln!(
            text,
            "  {:<14}{}{place}",
            phrases.times(seen),
            phrases.title(occurrence)
        )
        .expect("a string accepts every write");
    }
    if text.is_empty() {
        text = format!("{}\n", phrases.texts.calendar.nothing);
    }
    text
}

fn heading(day: Date, phrases: &Phrases, today: Date) -> String {
    let named = [today, today + 1.day()].contains(&day);
    let written = if day.year() == today.year() {
        phrases.dates.long_day(day)
    } else {
        format!("{} {}", phrases.dates.long_day(day), day.year())
    };
    if named {
        format!("{}, {written}", phrases.day_name(day, today))
    } else {
        written
    }
}
