use chrono::{Locale, NaiveDate};
use hytte_client::types::Language;
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Weekday};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dates(Language);

impl Dates {
    pub(crate) const fn new(language: Language) -> Self {
        Self(language)
    }

    #[must_use]
    pub fn month(self, day: Date) -> String {
        self.format(day, "%B", "%B")
    }

    #[must_use]
    pub fn weekday(self, day: Date) -> String {
        self.format(day, "%A", "%A")
    }

    #[must_use]
    pub fn short_weekday(self, day: Date) -> String {
        self.format(day, "%a", "%a")
    }

    #[must_use]
    pub fn short_day(self, day: Date) -> String {
        self.format(day, "%-d %b", "%-d. %b")
    }

    #[must_use]
    pub fn long_date(self, day: Date) -> String {
        self.format(day, "%-d %B %Y", "%-d. %B %Y")
    }

    #[must_use]
    pub fn long_day(self, day: Date) -> String {
        self.format(day, "%A %-d %B", "%A, %-d. %B")
    }

    #[must_use]
    pub fn time(self, moment: DateTime) -> String {
        moment.strftime("%H:%M").to_string()
    }

    fn format(self, day: Date, english: &str, german: &str) -> String {
        let (locale, format) = match self.0 {
            Language::De => (Locale::de_DE, german),
            Language::En => (Locale::en_GB, english),
        };
        chrono_date(day)
            .format_localized(format, locale)
            .to_string()
    }
}

fn chrono_date(day: Date) -> NaiveDate {
    NaiveDate::from_ymd_opt(
        day.year().into(),
        day.month().unsigned_abs().into(),
        day.day().unsigned_abs().into(),
    )
    .expect("chrono knows every day of jiff")
}

#[must_use]
pub fn start_of_week(day: Date) -> Date {
    let since_monday = day.weekday().since(Weekday::Monday);
    day - i32::from(since_monday).days()
}

#[must_use]
pub fn week_of(day: Date) -> [Date; 7] {
    let monday = start_of_week(day);
    [0, 1, 2, 3, 4, 5, 6].map(|weekday| monday + weekday.days())
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn dates_are_written_in_both_languages() {
        let day = date(2026, 3, 9);
        let [english, german] = [Language::En, Language::De].map(Dates);
        assert_eq!(english.long_day(day), "Monday 9 March");
        assert_eq!(german.long_day(day), "Montag, 9. März");
        assert_eq!(english.short_weekday(day), "Mon");
        assert_eq!(german.short_weekday(day), "Mo");
        assert_eq!(german.time(day.at(7, 5, 0, 0)), "07:05");
    }

    #[test]
    fn weeks_start_on_monday() {
        let week = week_of(date(2026, 3, 15));
        assert_eq!(week.first(), Some(&date(2026, 3, 9)));
        assert_eq!(week.last(), Some(&date(2026, 3, 15)));
    }
}
