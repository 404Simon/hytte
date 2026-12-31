use hytte_client::core::{Date, Repeat, RepeatEnd, Schedule, SeenOccurrence, Unit, Words, Zone};
use hytte_client::types::{Language, Name, Subscription};
use hytte_client::{DueReminder, Error, Occurrence, Project};
use jiff::civil::Time;
use jiff::{Timestamp, ToSpan};

use crate::dates::{Dates, week_of};
use crate::texts::{Texts, fill, texts_in};

const HOUR: i32 = 60;
const DAY: i32 = 24 * HOUR;

#[derive(Clone, Copy)]
pub struct Phrases {
    pub language: Language,
    pub texts: &'static Texts,
    pub dates: Dates,
}

impl Phrases {
    #[must_use]
    pub const fn new(language: Language) -> Self {
        Self {
            language,
            texts: texts_in(language),
            dates: Dates::new(language),
        }
    }

    #[must_use]
    pub fn title<'a>(
        &self,
        Occurrence {
            source, wording, ..
        }: &'a Occurrence,
    ) -> &'a str {
        match wording.title.as_str() {
            "" if source.event.data.locked => self.texts.calendar.busy,
            "" => self.texts.calendar.untitled,
            title => title,
        }
    }

    #[must_use]
    pub fn project_name<'a>(&self, project: &'a Project) -> &'a str {
        project
            .shared_name()
            .unwrap_or(self.texts.projects.personal)
    }

    #[must_use]
    pub fn invitation(&self, project: &Name, invited_by: Option<&Name>) -> String {
        let invites = &self.texts.invites;
        match invited_by {
            None => fill(invites.project, &[("project", project)]),
            Some(name) => fill(
                invites.project_by,
                &[("inviter", name), ("project", project)],
            ),
        }
    }

    #[must_use]
    pub fn day_name(&self, day: Date, today: Date) -> String {
        if day == today {
            self.texts.calendar.today.to_owned()
        } else if day == today + 1.day() {
            self.texts.calendar.tomorrow.to_owned()
        } else {
            self.dates.weekday(day)
        }
    }

    #[must_use]
    pub fn times(&self, seen: &SeenOccurrence) -> String {
        if !seen.ribbon {
            format!(
                "{}–{}",
                self.dates.time(seen.start),
                self.dates.time(seen.end)
            )
        } else if seen.all_day && seen.first_day == seen.last_day {
            self.texts.calendar.all_day.to_owned()
        } else {
            let day = self.dates.short_day(seen.last_day);
            fill(self.texts.calendar.until, &[("day", &day)])
        }
    }

    #[must_use]
    pub fn when(&self, Occurrence { seen, .. }: &Occurrence) -> String {
        let day = |day| self.dates.long_day(day);
        let time = |moment| self.dates.time(moment);
        let end_day = if seen.all_day {
            seen.last_day
        } else {
            seen.end.date()
        };
        let first = day(seen.first_day);
        match (seen.all_day, end_day == seen.first_day) {
            (true, true) => format!("{first}\n{}", self.texts.calendar.all_day),
            (true, false) => format!("{first} –\n{}", day(end_day)),
            (false, true) => format!("{first}\n{} – {}", time(seen.start), time(seen.end)),
            (false, false) => format!(
                "{first}\n{} – {}, {}",
                time(seen.start),
                day(end_day),
                time(seen.end)
            ),
        }
    }

    #[must_use]
    pub fn next_date(&self, schedule: &Schedule, today: Date, zone: &Zone) -> String {
        let seen = schedule.next_occurrence(today).seen_from(zone);
        let day = self.dates.long_day(seen.first_day);
        if seen.all_day {
            day
        } else {
            format!("{day}, {}", self.dates.time(seen.start))
        }
    }

    #[must_use]
    pub fn repeat(&self, Repeat { rule, end }: &Repeat) -> String {
        let texts = &self.texts.repeat;
        let pattern = rule.pattern();
        let (every, every_few) = match pattern.unit {
            Unit::Day => (texts.every.day, texts.every_few.day),
            Unit::Week => (texts.every.week, texts.every_few.week),
            Unit::Month => (texts.every.month, texts.every_few.month),
            Unit::Year => (texts.every.year, texts.every_few.year),
        };
        let pattern = match pattern.interval {
            1 => every.to_owned(),
            count => fill(every_few, &[("count", &count.to_string())]),
        };
        match end {
            RepeatEnd::Never => pattern,
            RepeatEnd::Until { date } => {
                let until = fill(texts.until, &[("day", &self.dates.long_date(*date))]);
                format!("{pattern} {until}")
            }
            RepeatEnd::Count { count } => {
                let times = fill(texts.times, &[("count", &count.to_string())]);
                format!("{pattern}, {times}")
            }
        }
    }

    #[must_use]
    pub fn reminder(&self, minutes: i32, all_day: bool) -> String {
        if all_day {
            self.reminder_at_time_of_day(minutes)
        } else {
            self.reminder_before_start(minutes)
        }
    }

    fn reminder_before_start(&self, minutes: i32) -> String {
        let texts = &self.texts.reminders;
        let lengths = &texts.lengths;
        let length = match minutes {
            0 => return texts.at_start.to_owned(),
            minutes if minutes % DAY == 0 => {
                count(minutes / DAY, lengths.day.one, lengths.day.other)
            }
            minutes if minutes % HOUR == 0 => {
                count(minutes / HOUR, lengths.hour.one, lengths.hour.other)
            }
            minutes => count(minutes, lengths.minute.one, lengths.minute.other),
        };
        fill(texts.before, &[("length", &length)])
    }

    fn reminder_at_time_of_day(&self, minutes: i32) -> String {
        let texts = &self.texts.reminders;
        let days = -(-minutes).div_euclid(DAY);
        let midnight = Date::MIN.to_datetime(Time::midnight());
        let time = self.dates.time(midnight + (days * DAY - minutes).minutes());
        let length = &texts.lengths.day;
        match days {
            ..=0 => fill(texts.same_day, &[("time", &time)]),
            1 => fill(texts.day_before, &[("time", &time)]),
            _ => fill(
                texts.days_before,
                &[
                    ("length", &count(days, length.one, length.other)),
                    ("time", &time),
                ],
            ),
        }
    }

    #[must_use]
    pub fn reminder_details(&self, reminder: &DueReminder, today: Date) -> String {
        let Occurrence { seen, wording, .. } = &reminder.occurrence;
        let day = self.dates.long_day(seen.first_day);
        let time = self.dates.time(seen.start);
        let start = match (seen.all_day, seen.first_day == today) {
            (true, _) => day,
            (false, true) => time,
            (false, false) => format!("{day}, {time}"),
        };
        match wording.location.as_str() {
            "" => start,
            location => format!("{start}\n{location}"),
        }
    }

    #[must_use]
    pub fn subscription_status(&self, subscription: &Subscription, zone: &Zone) -> String {
        let texts = &self.texts.subscriptions;
        let loaded = zone.local(Timestamp::from_second(subscription.loaded_at).unwrap_or_default());
        let status = if subscription.failed {
            texts.failed
        } else {
            texts.loaded
        };
        let day = self.dates.short_day(loaded.date());
        let time = self.dates.time(loaded);
        let status = fill(status, &[("day", &day), ("time", &time)]);
        if subscription.unreadable == 0 {
            return status;
        }
        let count = subscription.unreadable.to_string();
        format!("{status}\n{}", fill(texts.unreadable, &[("count", &count)]))
    }

    #[must_use]
    pub fn error(&self, error: &Error, messages: &[(u16, &str)]) -> String {
        const TOO_MANY_REQUESTS: u16 = 429;
        const INSUFFICIENT_STORAGE: u16 = 507;

        let texts = &self.texts.errors;
        match error {
            Error::Offline(_) => texts.offline.to_owned(),
            Error::Gateway => texts.gateway.to_owned(),
            Error::NoServer => texts.no_server.to_owned(),
            Error::Schedule(_) | Error::Span(_) => self.texts.editor.invalid.to_owned(),
            Error::Refused {
                status,
                retry_after_seconds,
            } if *status == TOO_MANY_REQUESTS => {
                let minutes = retry_after_seconds.unwrap_or_default().div_ceil(60).max(1);
                fill(
                    texts.too_many_attempts,
                    &[("minutes", &minutes.to_string())],
                )
            }
            Error::Refused {
                status: INSUFFICIENT_STORAGE,
                ..
            } => texts.disk_full.to_owned(),
            Error::Refused { status, .. } => messages
                .iter()
                .find(|(refused, _)| refused == status)
                .map_or(texts.unexpected, |(_, message)| message)
                .to_owned(),
            Error::LoggedOut
            | Error::Unreadable(_)
            | Error::Gone
            | Error::Storage(_)
            | Error::Daemon(_)
            | Error::Range(_) => texts.unexpected.to_owned(),
        }
    }

    #[must_use]
    pub fn sentence_words(&self) -> Words {
        let texts = &self.texts.sentence;
        let week = week_of(Date::MIN + 7.days());
        Words {
            today: texts.today.to_owned(),
            tomorrow: texts.tomorrow.to_owned(),
            on: texts.on.to_owned(),
            at: texts.at.to_owned(),
            clock: texts.clock.to_owned(),
            weekdays: week.map(|day| self.dates.weekday(day)).to_vec(),
            short_weekdays: week.map(|day| self.dates.short_weekday(day)).to_vec(),
        }
    }
}

fn count(number: i32, one: &str, other: &str) -> String {
    match number {
        1 => one.to_owned(),
        _ => fill(other, &[("count", &number.to_string())]),
    }
}

#[cfg(test)]
mod tests {
    use hytte_client::core::{Rule, Shape, Span};
    use hytte_client::types::{Address, Source};
    use jiff::civil::date;

    use super::*;

    const ENGLISH: Phrases = Phrases::new(Language::En);
    const GERMAN: Phrases = Phrases::new(Language::De);

    #[test]
    fn reminders_count_back_from_the_start() {
        assert_eq!(ENGLISH.reminder(0, false), "At the start");
        assert_eq!(ENGLISH.reminder(10, false), "10 minutes before");
        assert_eq!(ENGLISH.reminder(60, false), "1 hour before");
        assert_eq!(GERMAN.reminder(2 * DAY, false), "2 Tage vorher");
    }

    #[test]
    fn reminders_of_whole_days_name_the_time() {
        assert_eq!(ENGLISH.reminder(-9 * HOUR, true), "Same day at 09:00");
        assert_eq!(ENGLISH.reminder(6 * HOUR, true), "The day before at 18:00");
        assert_eq!(
            GERMAN.reminder(6 * DAY + 15 * HOUR, true),
            "7 Tage vorher um 09:00"
        );
    }

    #[test]
    fn a_subscription_counts_the_events_it_cannot_read() {
        let subscription = |unreadable| Subscription {
            id: "0190b5a0-0000-7000-8000-000000000000".parse().unwrap(),
            name: Name("Timetable".to_owned()),
            color: "#3b82d6".parse().unwrap(),
            source: Source::Address {
                address: Address("https://example.org/a.ics".to_owned()),
            },
            loaded_at: 0,
            failed: false,
            unreadable,
            links: Vec::new(),
        };
        let status =
            |unreadable| ENGLISH.subscription_status(&subscription(unreadable), &Zone::UTC);
        assert_eq!(status(0).lines().count(), 1);
        assert_eq!(
            status(3).lines().last(),
            Some("Events that Hytte cannot read: 3")
        );
    }

    #[test]
    fn a_repetition_names_its_end() {
        let repeat = |rule: &str, end| Repeat {
            rule: rule.parse::<Rule>().unwrap(),
            end,
        };
        let until = RepeatEnd::Until {
            date: date(2026, 5, 1),
        };
        let twice = RepeatEnd::Count {
            count: 2.try_into().unwrap(),
        };
        assert_eq!(
            ENGLISH.repeat(&repeat("FREQ=WEEKLY", until)),
            "Every week until 1 May 2026"
        );
        assert_eq!(
            GERMAN.repeat(&repeat("FREQ=DAILY;INTERVAL=3", twice)),
            "Alle 3 Tage, 2-mal"
        );
    }

    #[test]
    fn a_schedule_names_its_next_date() {
        let shape = Shape::AllDay {
            start: date(2026, 3, 9),
            end: date(2026, 3, 10),
        };
        let schedule = Schedule::from(Span::try_from(shape).unwrap());
        let next = ENGLISH.next_date(&schedule, date(2026, 3, 1), &Zone::UTC);
        assert_eq!(next, "Monday 9 March");
    }
}
