use hytte_client::types::Language;
use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Weekday};

const ENGLISH_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const GERMAN_MONTHS: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];
const MONTH_LETTERS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dates(Language);

impl Dates {
    pub(crate) const fn new(language: Language) -> Self {
        Self(language)
    }

    #[must_use]
    pub fn month(self, day: Date) -> String {
        self.month_name(day).to_owned()
    }

    #[must_use]
    pub fn weekday(self, day: Date) -> String {
        self.weekday_names(day).0.to_owned()
    }

    #[must_use]
    pub fn short_weekday(self, day: Date) -> String {
        self.weekday_names(day).1.to_owned()
    }

    #[must_use]
    pub fn short_day(self, day: Date) -> String {
        let month: String = self.month_name(day).chars().take(MONTH_LETTERS).collect();
        format!("{} {month}", self.number(day))
    }

    #[must_use]
    pub fn long_date(self, day: Date) -> String {
        format!(
            "{} {} {}",
            self.number(day),
            self.month_name(day),
            day.year()
        )
    }

    #[must_use]
    pub fn long_day(self, day: Date) -> String {
        let (weekday, number, month) = (self.weekday(day), self.number(day), self.month(day));
        match self.0 {
            Language::De => format!("{weekday}, {number} {month}"),
            Language::En => format!("{weekday} {number} {month}"),
        }
    }

    #[must_use]
    pub fn time(self, moment: DateTime) -> String {
        moment.strftime("%H:%M").to_string()
    }

    fn number(self, day: Date) -> String {
        match self.0 {
            Language::De => format!("{}.", day.day()),
            Language::En => day.day().to_string(),
        }
    }

    fn month_name(self, day: Date) -> &'static str {
        let names = match self.0 {
            Language::De => GERMAN_MONTHS,
            Language::En => ENGLISH_MONTHS,
        };
        let index = usize::from(day.month().unsigned_abs()) - 1;
        names.get(index).expect("a year has twelve months")
    }

    fn weekday_names(self, day: Date) -> (&'static str, &'static str) {
        match (self.0, day.weekday()) {
            (Language::De, Weekday::Monday) => ("Montag", "Mo"),
            (Language::De, Weekday::Tuesday) => ("Dienstag", "Di"),
            (Language::De, Weekday::Wednesday) => ("Mittwoch", "Mi"),
            (Language::De, Weekday::Thursday) => ("Donnerstag", "Do"),
            (Language::De, Weekday::Friday) => ("Freitag", "Fr"),
            (Language::De, Weekday::Saturday) => ("Samstag", "Sa"),
            (Language::De, Weekday::Sunday) => ("Sonntag", "So"),
            (Language::En, Weekday::Monday) => ("Monday", "Mon"),
            (Language::En, Weekday::Tuesday) => ("Tuesday", "Tue"),
            (Language::En, Weekday::Wednesday) => ("Wednesday", "Wed"),
            (Language::En, Weekday::Thursday) => ("Thursday", "Thu"),
            (Language::En, Weekday::Friday) => ("Friday", "Fri"),
            (Language::En, Weekday::Saturday) => ("Saturday", "Sat"),
            (Language::En, Weekday::Sunday) => ("Sunday", "Sun"),
        }
    }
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
        assert_eq!(english.short_day(day), "9 Mar");
        assert_eq!(german.short_day(day), "9. Mär");
        assert_eq!(english.long_date(day), "9 March 2026");
        assert_eq!(german.long_date(day), "9. März 2026");
        assert_eq!(german.time(day.at(7, 5, 0, 0)), "07:05");
    }

    #[test]
    fn weeks_start_on_monday() {
        let week = week_of(date(2026, 3, 15));
        assert_eq!(week.first(), Some(&date(2026, 3, 9)));
        assert_eq!(week.last(), Some(&date(2026, 3, 15)));
    }
}
