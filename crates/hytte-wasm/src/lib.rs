use std::collections::BTreeMap;

use hytte_core::{
    Block, Date, Exception, Pattern, Place, Range, Repeat, Rule, Schedule, SearchIndex,
    SeenOccurrence, Sentence, SentenceReader, Span, Wanted, Words, Zone,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const IMPORTS: &str = r#"
import type { Schemas } from "../api/client";
import type { Day, Moment } from "../api/schema";
"#;

#[wasm_bindgen]
pub struct Repetition {
    schedule: Schedule,
    exceptions: BTreeMap<Date, Exception>,
}

#[derive(Deserialize, Tsify)]
pub struct RepeatedEvent {
    schedule: Schedule,
    exceptions: Vec<EventException>,
}

#[derive(Deserialize, Tsify)]
struct EventException {
    #[tsify(type = "Day")]
    date: Date,
    cancelled: bool,
    changes: Changes,
}

#[derive(Deserialize, Tsify)]
struct Changes {
    #[tsify(optional, type = "Span | null")]
    span: Option<Span>,
}

#[wasm_bindgen]
impl Repetition {
    #[wasm_bindgen(constructor)]
    pub fn new(event: &Ts<RepeatedEvent>) -> Result<Self, JsError> {
        let RepeatedEvent {
            schedule,
            exceptions,
        } = event.to_rust()?;
        let exceptions = exceptions
            .into_iter()
            .filter_map(
                |EventException {
                     date,
                     cancelled,
                     changes,
                 }| {
                    if cancelled {
                        Some((date, Exception::Cancelled))
                    } else {
                        Some((date, Exception::Moved(changes.span?)))
                    }
                },
            )
            .collect();
        Ok(Self {
            schedule,
            exceptions,
        })
    }

    pub fn occurrences(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Day")] from: &str,
        #[wasm_bindgen(unchecked_param_type = "Day")] to: &str,
        zone: &str,
    ) -> Result<Vec<Ts<SeenOccurrence>>, JsError> {
        let zone: Zone = zone.parse()?;
        let range = Range::new(from.parse()?, to.parse()?, zone.clone())?;
        let occurrences = self.schedule.occurrences(&range, &self.exceptions);
        sent(
            occurrences
                .iter()
                .map(|occurrence| occurrence.seen_from(&zone)),
        )
    }

    #[wasm_bindgen(js_name = occurrenceOn)]
    pub fn occurrence_on(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Day")] date: &str,
        zone: &str,
    ) -> Result<Option<Ts<SeenOccurrence>>, JsError> {
        let zone: Zone = zone.parse()?;
        let occurrence = self.schedule.occurrence_on(date.parse()?, &self.exceptions);
        Ok(occurrence
            .map(|occurrence| occurrence.seen_from(&zone).into_ts())
            .transpose()?)
    }

    pub fn closest(&self, wanted: &Ts<Wanted>) -> Result<Option<Ts<SeenOccurrence>>, JsError> {
        let closest = self.schedule.closest(&wanted.to_rust()?, &self.exceptions);
        Ok(closest.map(|seen| seen.into_ts()).transpose()?)
    }
}

#[wasm_bindgen]
pub struct TextIndex(SearchIndex);

#[wasm_bindgen]
impl TextIndex {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(texts: Vec<String>) -> Self {
        Self(SearchIndex::new(texts))
    }

    #[must_use]
    pub fn find(&self, query: &str) -> Vec<usize> {
        self.0.find(query)
    }
}

#[wasm_bindgen(js_name = patternOf)]
pub fn pattern_of(rule: &str) -> Result<Ts<Pattern>, JsError> {
    Ok(rule.parse::<Rule>()?.pattern().into_ts()?)
}

#[wasm_bindgen(js_name = nextOccurrence)]
pub fn next_occurrence(
    schedule: &Ts<Schedule>,
    #[wasm_bindgen(unchecked_param_type = "Day")] today: &str,
    zone: &str,
) -> Result<Ts<SeenOccurrence>, JsError> {
    let occurrence = schedule.to_rust()?.next_occurrence(today.parse()?);
    Ok(occurrence.seen_from(&zone.parse()?).into_ts()?)
}

#[wasm_bindgen(js_name = laterPart)]
pub fn later_part(
    schedule: &Ts<Schedule>,
    #[wasm_bindgen(unchecked_param_type = "Day")] date: &str,
) -> Result<Ts<Schedule>, JsError> {
    let (_, later) = schedule
        .to_rust()?
        .split(date.parse()?)
        .ok_or_else(|| JsError::new("the series has no later part on this date"))?;
    Ok(later.into_ts()?)
}

#[wasm_bindgen(js_name = moveSeries)]
pub fn move_series(
    schedule: &Ts<Schedule>,
    #[wasm_bindgen(unchecked_param_type = "Day")] date: &str,
    span: &Ts<Span>,
) -> Result<Ts<Schedule>, JsError> {
    let schedule = schedule.to_rust()?;
    Ok(schedule.moved(date.parse()?, &span.to_rust()?)?.into_ts()?)
}

#[wasm_bindgen(js_name = readSentence)]
pub fn read_sentence(
    text: &str,
    #[wasm_bindgen(unchecked_param_type = "Day")] today: &str,
    #[wasm_bindgen(unchecked_param_type = "Day")] usual_day: &str,
    words: &Ts<Words>,
) -> Result<Ts<Sentence>, JsError> {
    let reader = SentenceReader::new(words.to_rust()?)?;
    Ok(reader
        .read(text, today.parse()?, usual_day.parse()?)
        .into_ts()?)
}

#[derive(Serialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct Import {
    events: Vec<ImportedEvent>,
    is_complete: bool,
}

#[derive(Serialize, Tsify)]
pub struct ImportedEvent {
    title: String,
    location: String,
    description: String,
    seen: SeenOccurrence,
    #[tsify(type = "Schemas[\"Repeat\"] | null")]
    repeat: Option<Repeat>,
}

#[wasm_bindgen(js_name = readCalendars)]
pub fn read_calendars(files: Vec<String>, zone: &str) -> Result<Ts<Import>, JsError> {
    let zone = zone.parse()?;
    let hytte_ics::Import {
        events,
        is_complete,
    } = hytte_ics::Import::from_files(files, &zone);
    let events = events.into_iter().map(|event| ImportedEvent {
        seen: event.seen_from(&zone),
        repeat: event.schedule.repeat().cloned(),
        title: event.details.title,
        location: event.details.location,
        description: event.details.description,
    });
    let import = Import {
        events: events.collect(),
        is_complete,
    };
    Ok(import.into_ts()?)
}

#[wasm_bindgen(js_name = placeInLanes)]
pub fn place_in_lanes(
    occurrences: Vec<Ts<SeenOccurrence>>,
    #[wasm_bindgen(unchecked_param_type = "Day")] first: &str,
    columns: i32,
) -> Result<Vec<Ts<Place>>, JsError> {
    let occurrences = received(occurrences)?;
    sent(hytte_core::place_in_lanes(
        &occurrences,
        first.parse()?,
        columns,
    ))
}

#[wasm_bindgen(js_name = placeInColumns)]
pub fn place_in_columns(
    occurrences: Vec<Ts<SeenOccurrence>>,
    #[wasm_bindgen(unchecked_param_type = "Day")] day: &str,
) -> Result<Vec<Ts<Block>>, JsError> {
    let occurrences = received(occurrences)?;
    sent(hytte_core::place_in_columns(&occurrences, day.parse()?))
}

fn received<T: Tsify + DeserializeOwned>(values: Vec<Ts<T>>) -> Result<Vec<T>, JsError>
where
    T::JsType: Clone,
{
    Ok(values
        .into_iter()
        .map(|value| value.to_rust())
        .collect::<Result<_, _>>()?)
}

fn sent<T: Tsify + Serialize>(values: impl IntoIterator<Item = T>) -> Result<Vec<Ts<T>>, JsError> {
    Ok(values
        .into_iter()
        .map(|value| value.into_ts())
        .collect::<Result<_, _>>()?)
}
