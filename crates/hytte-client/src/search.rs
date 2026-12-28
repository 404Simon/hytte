use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use hytte_api::{Answer, CalendarId, Member, ProjectId};
use hytte_core::{Date, SearchIndex, Wanted, Zone};
use jiff::civil::DateTime;

use crate::copy::{Event, Project};
use crate::occurrence::{Occurrence, Source, shown_calendars, shown_events};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filters {
    pub calendars: HashSet<CalendarId>,
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub email: Option<String>,
    pub answer: AnswerFilter,
    pub repetition: Repetition,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnswerFilter {
    #[default]
    Any,
    Is(Option<Answer>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Repetition {
    #[default]
    Any,
    Repeating,
    Single,
}

impl Filters {
    #[must_use]
    pub fn count(&self) -> usize {
        [
            !self.calendars.is_empty(),
            self.from.is_some() || self.to.is_some(),
            self.email.is_some(),
            self.answer != AnswerFilter::Any,
            self.repetition != Repetition::Any,
        ]
        .into_iter()
        .filter(|used| *used)
        .count()
    }
}

pub struct Query<'a> {
    pub text: &'a str,
    pub filters: &'a Filters,
    pub own_email: &'a str,
    pub members: &'a HashMap<ProjectId, Vec<Member>>,
    pub now: DateTime,
    pub zone: &'a Zone,
}

#[derive(Clone, Debug, Default)]
pub struct Found {
    pub upcoming: Vec<Occurrence>,
    pub past: Vec<Occurrence>,
}

pub struct Search {
    projects: Vec<Arc<Project>>,
    entries: Vec<Entry>,
    index: SearchIndex,
}

struct Entry {
    source: Source,
    date: Option<Date>,
}

impl Search {
    #[must_use]
    pub fn new(projects: Vec<Arc<Project>>, personal_name: &str) -> Self {
        let entries: Vec<_> = projects
            .iter()
            .flat_map(|project| {
                let calendars = project
                    .calendars
                    .iter()
                    .map(|calendar| (calendar.id, Arc::clone(calendar)))
                    .collect();
                shown_events(project, &calendars).collect::<Vec<_>>()
            })
            .flat_map(|source| {
                let dates = own_dates(&source.event).into_iter().map(Some);
                std::iter::once(None)
                    .chain(dates)
                    .map(|date| Entry {
                        source: source.clone(),
                        date,
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let index = SearchIndex::new(entries.iter().map(|Entry { source, date }| {
            let wording = source.event.wording(*date);
            [
                &wording.title,
                &wording.location,
                &wording.description,
                source.calendar.name.as_str(),
                source.project.shared_name().unwrap_or(personal_name),
            ]
            .join("\n")
        }));
        Self {
            projects,
            entries,
            index,
        }
    }

    #[must_use]
    pub fn find(&self, query: &Query<'_>) -> Option<Found> {
        if query.text.trim().is_empty() && query.filters.count() == 0 {
            return None;
        }
        let wanted = &query.filters.calendars;
        let shown = shown_calendars(&self.projects, |calendar| {
            wanted.is_empty() || wanted.contains(&calendar.id)
        });
        let mut by_event: HashMap<_, Vec<&Entry>> = HashMap::new();
        for position in self.index.find(query.text) {
            let Some(entry) = self.entries.get(position) else {
                continue;
            };
            let calendar = entry.source.calendar.id;
            if shown.contains_key(&calendar) && entry.passes(query) {
                let event = (calendar, entry.source.event.data.id);
                by_event.entry(event).or_default().push(entry);
            }
        }
        let mut found: Vec<_> = by_event
            .into_values()
            .flat_map(|matches| occurrences_of(&matches, query))
            .collect();
        found.sort_by(|a, b| {
            let key = |occurrence: &Occurrence| (occurrence.seen.start, *occurrence.id().event);
            key(a).cmp(&key(b))
        });
        let (upcoming, mut past): (Vec<_>, Vec<_>) = found
            .into_iter()
            .partition(|occurrence| occurrence.seen.end > query.now);
        past.reverse();
        Some(Found { upcoming, past })
    }
}

fn occurrences_of(matches: &[&Entry], query: &Query<'_>) -> Vec<Occurrence> {
    let Filters { from, to, .. } = *query.filters;
    if let Some(series) = matches.iter().find(|entry| entry.date.is_none()) {
        let matching: HashSet<_> = matches.iter().filter_map(|entry| entry.date).collect();
        let except = own_dates(&series.source.event)
            .into_iter()
            .filter(|date| !matching.contains(date))
            .collect();
        let wanted = Wanted {
            from,
            to,
            except,
            now: query.now,
            zone: query.zone.clone(),
        };
        return series.source.closest(&wanted).into_iter().collect();
    }
    matches
        .iter()
        .filter_map(|entry| entry.source.occurrence_on(entry.date?, query.zone))
        .filter(|occurrence| {
            from.is_none_or(|from| occurrence.seen.last_day >= from)
                && to.is_none_or(|to| occurrence.seen.first_day <= to)
        })
        .collect()
}

impl Entry {
    fn passes(&self, query: &Query<'_>) -> bool {
        let filters = query.filters;
        let repetition_fits = match filters.repetition {
            Repetition::Any => true,
            Repetition::Repeating => self.source.event.repeats(),
            Repetition::Single => !self.source.event.repeats(),
        };
        if !repetition_fits {
            return false;
        }
        if filters.email.is_none() && filters.answer == AnswerFilter::Any {
            return true;
        }
        let project = self.source.project.id();
        let members = query.members.get(&project).map_or(&[][..], Vec::as_slice);
        let answers = self.source.answers_by_email(members, self.date);
        let person_fits = filters
            .email
            .as_ref()
            .is_none_or(|email| answers.contains_key(email));
        person_fits
            && match filters.answer {
                AnswerFilter::Any => true,
                AnswerFilter::Is(answer) => answers.get(query.own_email) == Some(&answer),
            }
    }
}

fn own_dates(event: &Event) -> BTreeSet<Date> {
    let data = &event.data;
    let exceptions = data.exceptions.iter().map(|exception| exception.date);
    let answers = data.answers.iter().filter_map(|answer| answer.date);
    let extras = data.extras.iter().filter_map(|extras| extras.date);
    exceptions.chain(answers).chain(extras).collect()
}
