use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Time, Weekday};
use regex::{Captures, Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use wasm_bindgen::prelude::*;

const TIME: &str = r"(\d{1,2})(?::(\d{2}))?(?:\s*(CLOCK))?";

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Words {
    pub today: String,
    pub tomorrow: String,
    pub on: String,
    pub at: String,
    pub clock: String,
    pub weekdays: Vec<String>,
    pub short_weekdays: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Sentence {
    pub title: String,
    pub when: Option<When>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub enum When {
    Day {
        #[cfg_attr(feature = "typescript", tsify(type = "Day"))]
        day: Date,
    },
    Times {
        #[cfg_attr(feature = "typescript", tsify(type = "Moment"))]
        start: DateTime,
        #[cfg_attr(feature = "typescript", tsify(type = "Moment"))]
        end: DateTime,
    },
}

pub struct SentenceReader {
    words: Words,
    day: Regex,
    times: Regex,
}

impl SentenceReader {
    pub fn new(words: Words) -> Result<Self, regex::Error> {
        let Words { on, at, clock, .. } = &words;
        let [on, at, clock] = [on, at, clock].map(|word| regex::escape(word));
        let long = alternatives(
            [&words.today, &words.tomorrow]
                .into_iter()
                .chain(&words.weekdays),
        );
        let short = alternatives(&words.short_weekdays);
        let day =
            format!(r"^(?:{on}\s+)?(?:({long})(?:$|[\s,])|({short})(?:\s*$|,|\s+(?:{at}\s+)?\d))");
        let time = TIME.replace("CLOCK", &format!("am|pm|{clock}"));
        let times = format!(r"^({at}\s+)?{time}(?:\s*[-–]\s*{time})?(?:$|[\s,])");
        Ok(Self {
            day: ignoring_case(&day)?,
            times: ignoring_case(&times)?,
            words,
        })
    }

    #[must_use]
    pub fn read(&self, text: &str, today: Date, usual_day: Date) -> Sentence {
        let (rest, day) = extract(text, |part| self.find_day(part, today));
        let (rest, times) = extract(&rest, |part| self.find_times(part));
        let when = match (day, times) {
            (day, Some((start, end))) => {
                let start = day.unwrap_or(usual_day).to_datetime(start);
                let end = end.map_or_else(
                    || start + 1.hour(),
                    |end| {
                        let end = start.date().to_datetime(end);
                        if end > start { end } else { end + 1.day() }
                    },
                );
                Some(When::Times { start, end })
            }
            (Some(day), None) => Some(When::Day { day }),
            (None, None) => None,
        };
        let title = rest
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace(" ,", ",");
        Sentence {
            title: title.trim_matches([' ', ',']).to_owned(),
            when,
        }
    }

    fn find_day(&self, text: &str, today: Date) -> Option<(usize, Date)> {
        let captures = self.day.captures(text)?;
        let name = captures.get(1).or_else(|| captures.get(2))?;
        Some((name.end(), self.day_named(name.as_str(), today)?))
    }

    fn day_named(&self, name: &str, today: Date) -> Option<Date> {
        let is_name = |word: &String| word.to_lowercase() == name.to_lowercase();
        if is_name(&self.words.today) {
            return Some(today);
        }
        if is_name(&self.words.tomorrow) {
            return today.tomorrow().ok();
        }
        let Words {
            weekdays,
            short_weekdays,
            ..
        } = &self.words;
        let position = [weekdays, short_weekdays]
            .into_iter()
            .find_map(|names| names.iter().position(is_name))?;
        let weekday = Weekday::from_monday_zero_offset(position.try_into().ok()?).ok()?;
        today.nth_weekday(1, weekday).ok()
    }

    fn find_times(&self, text: &str) -> Option<(usize, (Time, Option<Time>))> {
        let captures = self.times.captures(text)?;
        let is_time = [1, 3, 4, 6, 7]
            .iter()
            .any(|group| captures.get(*group).is_some());
        if !is_time {
            return None;
        }
        let half = |group| captures.get(group).map(|half| half.as_str());
        let end = time_in(&captures, 5, half(7));
        let own = time_in(&captures, 2, half(4))?;
        let shared = time_in(&captures, 2, half(7)).filter(|shared| Some(*shared) < end);
        let start = if half(4).is_none() {
            shared.unwrap_or(own)
        } else {
            own
        };
        let length = captures.get(0)?.as_str().trim_end_matches(',').trim_end();
        Some((length.len(), (start, end)))
    }
}

fn alternatives<'a>(words: impl IntoIterator<Item = &'a String>) -> String {
    words
        .into_iter()
        .map(|word| regex::escape(word))
        .collect::<Vec<_>>()
        .join("|")
}

fn ignoring_case(pattern: &str) -> Result<Regex, regex::Error> {
    RegexBuilder::new(pattern).case_insensitive(true).build()
}

fn extract<T>(text: &str, find: impl Fn(&str) -> Option<(usize, T)>) -> (String, Option<T>) {
    let mut after_space = true;
    for (position, letter) in text.char_indices() {
        if after_space
            && let Some((before, part)) = text.split_at_checked(position)
            && let Some((length, found)) = find(part)
            && let Some(after) = part.get(length..)
        {
            return ([before, after].concat(), Some(found));
        }
        after_space = letter.is_whitespace();
    }
    (text.to_owned(), None)
}

fn time_in(captures: &Captures<'_>, group: usize, half: Option<&str>) -> Option<Time> {
    let number = |group| captures.get(group)?.as_str().parse::<i8>().ok();
    let hour = number(group)?;
    let hour = match half.map(str::to_lowercase).as_deref() {
        Some("am") => hour % 12,
        Some("pm") => hour % 12 + 12,
        _ => hour,
    };
    Time::new(hour, number(group + 1).unwrap_or(0), 0, 0).ok()
}
