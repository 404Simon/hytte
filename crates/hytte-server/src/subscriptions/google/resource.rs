mod extras;

use std::collections::{BTreeMap, BTreeSet};

pub use self::extras::write_extras;
use super::super::source::{SourceCalendar, SourceEvent};
use crate::events::{Answer, Changes, ImportedEvent};
use hytte_core::{Date, InvalidSpan, Moment, Repeat, RepeatEnd, Schedule, Shape, Span, Zone};
use hytte_ics::{Details, Exception, read_recurrence};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Resource {
    pub id: String,
    pub status: String,
    pub recurring_event_id: Option<String>,
    original_start_time: Option<Point>,
    summary: String,
    description: String,
    location: String,
    start: Option<Point>,
    end: Option<Point>,
    recurrence: Vec<String>,
    transparency: String,
    visibility: String,
    attendees: Vec<Attendee>,
    organizer: Person,
    creator: Person,
    html_link: String,
    hangout_link: String,
    conference_data: Conference,
    attachments: Vec<File>,
    guests_can_modify: bool,
    locked: bool,
    event_type: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum Point {
    #[serde(rename_all = "camelCase")]
    Time {
        date_time: Timestamp,
        time_zone: Option<String>,
    },
    Day {
        date: Date,
    },
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Attendee {
    #[serde(rename = "self")]
    is_self: bool,
    email: String,
    display_name: Option<String>,
    resource: bool,
    optional: bool,
    additional_guests: u32,
    comment: String,
    response_status: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Person {
    #[serde(rename = "self")]
    is_self: bool,
    email: String,
    display_name: Option<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Conference {
    entry_points: Vec<EntryPoint>,
    create_request: CreateRequest,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CreateRequest {
    status: RequestStatus,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct RequestStatus {
    status_code: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct EntryPoint {
    #[serde(rename = "entryPointType")]
    kind: String,
    uri: String,
    label: Option<String>,
    pin: Option<String>,
    passcode: Option<String>,
    password: Option<String>,
    access_code: Option<String>,
    meeting_code: Option<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct File {
    file_url: String,
    title: String,
}

struct Invitation {
    answer: Option<Answer>,
}

#[derive(Debug, thiserror::Error)]
enum Unreadable {
    #[error("the event has no time")]
    NoTime,
    #[error(transparent)]
    Span(#[from] InvalidSpan),
    #[error("the repetition is not supported")]
    Recurrence,
}

pub fn calendar(resources: Vec<Resource>, zone: &Zone) -> SourceCalendar {
    let mut changed: BTreeMap<String, Vec<Resource>> = BTreeMap::new();
    let mut events = Vec::new();
    for resource in resources {
        match &resource.recurring_event_id {
            Some(series) => changed.entry(series.clone()).or_default().push(resource),
            None => events.push(resource),
        }
    }
    let series: Vec<_> = events
        .into_iter()
        .map(|event| {
            let changed = changed.remove(&event.id).unwrap_or_default();
            (event, changed)
        })
        .collect();
    let single = changed
        .into_values()
        .flatten()
        .filter(|event| !event.is_cancelled())
        .map(|event| (event, Vec::new()));
    let mut calendar = SourceCalendar {
        events: Vec::new(),
        unreadable: 0,
    };
    for (event, changed) in series.into_iter().chain(single) {
        if event.event_type == "workingLocation" {
            continue;
        }
        let id = event.id.clone();
        match read(event, &changed, zone) {
            Ok(event) => calendar.events.push(event),
            Err(error) => {
                tracing::warn!("read the Google event {id}: {error}");
                calendar.unreadable += 1;
            }
        }
    }
    calendar
}

fn read(event: Resource, changed: &[Resource], zone: &Zone) -> Result<SourceEvent, Unreadable> {
    let span = event.span(zone)?;
    let (schedule, cancelled) = if event.recurrence.is_empty() {
        (Schedule::from(span), BTreeSet::new())
    } else {
        read_recurrence(&span, &event.recurrence).map_err(|_| Unreadable::Recurrence)?
    };
    let mut exceptions: BTreeMap<_, _> = cancelled
        .into_iter()
        .map(|date| (date, Exception::Cancelled))
        .collect();
    let mut answers = event.invitation().map(|invitation| {
        invitation
            .answer
            .into_iter()
            .map(|answer| (String::new(), answer))
            .collect::<BTreeMap<_, _>>()
    });
    let mut extras = vec![event.extras(None)];
    let original_day = |occurrence: &Resource| occurrence.original_day(schedule.span(), zone);
    let dates = schedule.repeats_on_any(changed.iter().filter_map(original_day).collect());
    for occurrence in changed {
        let Some(date) = original_day(occurrence).filter(|date| dates.contains(date)) else {
            continue;
        };
        if occurrence.is_cancelled() {
            exceptions.insert(date, Exception::Cancelled);
            continue;
        }
        if let Some(answers) = &mut answers
            && let Some(answer) = occurrence
                .invitation()
                .and_then(|invitation| invitation.answer)
            && answers.get("") != Some(&answer)
        {
            answers.insert(date.to_string(), answer);
        }
        extras.push(occurrence.extras(Some(date)));
        let details = occurrence.details();
        let Ok(span) = occurrence.span(zone) else {
            continue;
        };
        if details != event.details() || span != schedule.span().starting_on(date) {
            exceptions.insert(date, Exception::Changed { details, span });
        }
    }
    let has_other_dates = event
        .recurrence
        .iter()
        .any(|line| !line.starts_with("RRULE") && !line.starts_with("EXDATE"));
    let is_invitation = answers.is_some();
    Ok(SourceEvent {
        details: event.details(),
        busy: !event.is_free()
            && answers.as_ref().and_then(|answers| answers.get("")) != Some(&Answer::No),
        locked: event.locked
            || has_other_dates
            || !["", "default"].contains(&event.event_type.as_str())
            || (is_invitation && !event.guests_can_modify),
        source: event.id,
        schedule,
        exceptions,
        answers,
        extras,
    })
}

impl Resource {
    pub fn is_cancelled(&self) -> bool {
        self.status == "cancelled"
    }

    fn details(&self) -> Details {
        Details {
            title: self.summary.clone(),
            description: plain_text(&self.description),
            location: self.location.clone(),
        }
    }

    fn me(&self) -> Option<&Attendee> {
        self.attendees.iter().find(|attendee| attendee.is_self)
    }

    pub fn invited_as(&self) -> Option<&str> {
        self.me().map(|attendee| attendee.email.as_str())
    }

    fn invitation(&self) -> Option<Invitation> {
        let me = self.me()?;
        if self.organizer.is_self {
            return None;
        }
        Some(Invitation {
            answer: me.answer(),
        })
    }

    fn is_private(&self) -> bool {
        ["private", "confidential"].contains(&self.visibility.as_str())
    }

    fn is_free(&self) -> bool {
        self.transparency == "transparent"
    }

    fn span(&self, zone: &Zone) -> Result<Span, Unreadable> {
        let shape = match (&self.start, &self.end) {
            (Some(Point::Day { date: start }), Some(Point::Day { date: end })) => Shape::AllDay {
                start: *start,
                end: *end,
            },
            (Some(start), Some(end)) => Shape::Timed {
                start: start.moment(zone).ok_or(Unreadable::NoTime)?,
                end: end.moment(zone).ok_or(Unreadable::NoTime)?,
            },
            _ => return Err(Unreadable::NoTime),
        };
        Ok(shape.try_into()?)
    }

    fn original_day(&self, series: &Span, zone: &Zone) -> Option<Date> {
        match self.original_start_time.as_ref()? {
            Point::Day { date } => Some(*date),
            time @ Point::Time { .. } => {
                let moment = time.moment(zone)?;
                Some(match series.shape() {
                    Shape::Timed { start, .. } => moment.seen_from(&start.zone).date(),
                    Shape::AllDay { .. } => moment.local.date(),
                })
            }
        }
    }
}

impl Attendee {
    fn answer(&self) -> Option<Answer> {
        match self.response_status.as_str() {
            "accepted" => Some(Answer::Yes),
            "declined" => Some(Answer::No),
            "tentative" => Some(Answer::Maybe),
            _ => None,
        }
    }
}

impl Point {
    fn moment(&self, calendar_zone: &Zone) -> Option<Moment> {
        match self {
            Self::Day { .. } => None,
            Self::Time {
                date_time,
                time_zone,
            } => {
                let named = time_zone.as_ref().and_then(|zone| zone.parse().ok());
                let zone = named.as_ref().unwrap_or(calendar_zone);
                let utc = Moment {
                    local: jiff::tz::Offset::UTC.to_datetime(*date_time),
                    zone: utc(),
                };
                Some(Moment {
                    local: utc.seen_from(zone),
                    zone: zone.clone(),
                })
            }
        }
    }
}

fn utc() -> Zone {
    "UTC".parse().expect("UTC is a time zone")
}

fn target(tag: &str) -> Option<&str> {
    let (_, after) = tag.split_once("href=\"")?;
    let (url, _) = after.split_once('"')?;
    url.starts_with("http").then_some(url)
}

fn plain_text(html: &str) -> String {
    let mut text = String::new();
    let mut rest = html;
    let mut has_tags = false;
    let mut link = None;
    while let Some(start) = rest.find('<') {
        let (before, tag) = rest.split_at(start);
        text.push_str(before);
        let inside = tag.trim_start_matches('<').trim_start_matches('/');
        match tag.find('>') {
            Some(end) if inside.starts_with(|letter: char| letter.is_ascii_alphabetic()) => {
                has_tags = true;
                let name = tag.get(..end).unwrap_or_default().to_ascii_lowercase();
                if ["<br", "</p", "</li", "</div"]
                    .iter()
                    .any(|line_end| name.starts_with(line_end))
                {
                    text.push('\n');
                }
                if name.starts_with("<a ") {
                    link = target(tag.get(..end).unwrap_or_default()).map(|url| (url, text.len()));
                }
                if name.starts_with("</a")
                    && let Some((url, start)) = link.take()
                    && !text.get(start..).unwrap_or_default().contains(url)
                {
                    text = format!("{text} ({url})");
                }
                rest = tag.get(end + 1..).unwrap_or_default();
            }
            _ => {
                text.push('<');
                rest = tag.get(1..).unwrap_or_default();
            }
        }
    }
    text.push_str(rest);
    for (entity, letter) in [
        ("&nbsp;", " "),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&amp;", "&"),
    ] {
        text = text.replace(entity, letter);
    }
    if has_tags {
        text.trim().to_owned()
    } else {
        text
    }
}

pub fn write_event(event: &ImportedEvent, before: Option<&ImportedEvent>) -> Map<String, Value> {
    let texts = |event: &ImportedEvent| Changes {
        title: Some(event.title.clone()),
        description: Some(event.description.clone()),
        location: Some(event.location.clone()),
        ..Changes::default()
    };
    let mut fields = write_changes(&texts(event), before.map(texts).as_ref());
    if before.map(|event| &event.schedule) != Some(&event.schedule) {
        write_span(&mut fields, event.schedule.span());
        fields.insert("recurrence".to_owned(), write_recurrence(&event.schedule));
    }
    fields
}

pub fn write_changes(changes: &Changes, before: Option<&Changes>) -> Map<String, Value> {
    let nothing = Changes::default();
    let before = before.unwrap_or(&nothing);
    let mut fields = Map::new();
    if let Some(title) = &changes.title
        && before.title.as_ref() != Some(title)
    {
        fields.insert("summary".to_owned(), title.as_str().into());
    }
    if let Some(description) = &changes.description
        && before.description.as_ref() != Some(description)
    {
        fields.insert("description".to_owned(), description.as_str().into());
    }
    if let Some(location) = &changes.location
        && before.location.as_ref() != Some(location)
    {
        fields.insert("location".to_owned(), location.as_str().into());
    }
    if let Some(span) = &changes.span
        && before.span.as_ref() != Some(span)
    {
        write_span(&mut fields, span);
    }
    fields
}

pub fn write_answer(email: &str, answer: Option<Answer>) -> Map<String, Value> {
    let status = match answer {
        Some(Answer::Yes) => "accepted",
        Some(Answer::No) => "declined",
        Some(Answer::Maybe) => "tentative",
        None => "needsAction",
    };
    Map::from_iter([
        ("attendeesOmitted".to_owned(), true.into()),
        (
            "attendees".to_owned(),
            json!([{ "email": email, "responseStatus": status }]),
        ),
    ])
}

pub fn original_start(schedule: &Schedule, date: Date) -> String {
    match schedule.span().starting_on(date).shape() {
        Shape::AllDay { start, .. } => start.to_string(),
        Shape::Timed { start, .. } => start.timestamp().to_string(),
    }
}

fn write_span(fields: &mut Map<String, Value>, span: &Span) {
    let day = |date: &Date| json!({ "date": date, "dateTime": null, "timeZone": null });
    let time = |Moment { local, zone }: &Moment| json!({ "date": null, "dateTime": local, "timeZone": zone });
    let (start, end) = match span.shape() {
        Shape::AllDay { start, end } => (day(start), day(end)),
        Shape::Timed { start, end } => (time(start), time(end)),
    };
    fields.insert("start".to_owned(), start);
    fields.insert("end".to_owned(), end);
}

fn write_recurrence(schedule: &Schedule) -> Value {
    let Some(Repeat { rule, end }) = schedule.repeat() else {
        return Value::Null;
    };
    let rule = String::from(rule.clone());
    let end = match end {
        RepeatEnd::Never => String::new(),
        RepeatEnd::Count { count } => format!(";COUNT={count}"),
        RepeatEnd::Until { date } => match schedule.span().shape() {
            Shape::AllDay { .. } => format!(";UNTIL={}", date.strftime("%Y%m%d")),
            Shape::Timed { start, .. } => {
                let last = Moment {
                    local: date.to_datetime(start.local.time()),
                    zone: start.zone.clone(),
                };
                format!(
                    ";UNTIL={}",
                    last.seen_from(&utc()).strftime("%Y%m%dT%H%M%SZ")
                )
            }
        },
    };
    json!([format!("RRULE:{rule}{end}")])
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn series() -> impl Strategy<Value = Schedule> {
        let rules = prop::sample::select(&[
            "FREQ=DAILY;INTERVAL=3",
            "FREQ=WEEKLY;BYDAY=MO,FR",
            "FREQ=MONTHLY;BYDAY=-1SU",
            "FREQ=YEARLY",
        ]);
        let day = (1600..=9999_i16, 1..=12_i8, 1..=28_i8)
            .prop_map(|(year, month, day)| Date::new(year, month, day).unwrap());
        let end = prop_oneof![
            Just(json!({ "kind": "never" })),
            (1..1000_u32).prop_map(|count| json!({ "kind": "count", "count": count })),
            day.clone()
                .prop_map(|date| json!({ "kind": "until", "date": date })),
        ];
        let zone = prop::sample::select(&["Europe/Berlin", "Pacific/Kiritimati", "Asia/Kolkata"]);
        (day, 0..24_i8, zone, any::<bool>(), rules, end).prop_filter_map(
            "not a series",
            |(day, hour, zone, all_day, rule, end)| {
                let span = if all_day {
                    json!({ "kind": "allDay", "start": day, "end": day.tomorrow().ok()? })
                } else {
                    let moment = json!({ "local": day.at(hour, 0, 0, 0), "zone": zone });
                    json!({ "kind": "timed", "start": moment, "end": moment })
                };
                let span = serde_json::from_value(span).ok()?;
                let repeat = serde_json::from_value(json!({ "rule": rule, "end": end })).unwrap();
                Schedule::from_first_match(&span, repeat).ok()
            },
        )
    }

    proptest! {
        #[test]
        fn a_series_comes_back_from_google_unchanged(series in series()) {
            let lines: Vec<String> = serde_json::from_value(write_recurrence(&series)).unwrap();
            let read = read_recurrence(series.span(), &lines).unwrap();
            prop_assert_eq!(read, (series, BTreeSet::new()));
        }
    }
}
