#![expect(clippy::unwrap_used, reason = "a failing test helper should panic")]

use hytte_core::{Date, Sentence, SentenceReader, When, Words};
use serde_json::json;

const SATURDAY: &str = "2026-12-26";
const USUAL_DAY: &str = "2027-02-01";

fn english() -> Words {
    serde_json::from_value(json!({
        "today": "today", "tomorrow": "tomorrow", "on": "on", "at": "at", "clock": "o’clock",
        "weekdays": ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"],
        "shortWeekdays": ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
    }))
    .unwrap()
}

fn german() -> Words {
    serde_json::from_value(json!({
        "today": "heute", "tomorrow": "morgen", "on": "am", "at": "um", "clock": "uhr",
        "weekdays":
            ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"],
        "shortWeekdays": ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
    }))
    .unwrap()
}

fn read(words: Words, text: &str) -> (String, String) {
    let date = |value: &str| value.parse::<Date>().unwrap();
    let reader = SentenceReader::new(words).unwrap();
    let Sentence { title, when } = reader.read(text, date(SATURDAY), date(USUAL_DAY));
    let when = match when {
        None => String::new(),
        Some(When::Day { day }) => day.to_string(),
        Some(When::Times { start, end }) => {
            format!(
                "{} – {}",
                start.strftime("%F %H:%M"),
                end.strftime("%F %H:%M")
            )
        }
    };
    (title, when)
}

fn check(words: fn() -> Words, cases: &[(&str, &str, &str)]) {
    for (text, title, when) in cases {
        assert_eq!(
            read(words(), text),
            ((*title).to_owned(), (*when).to_owned()),
            "{text}"
        );
    }
}

#[test]
fn a_day_is_found_in_the_text() {
    check(
        english,
        &[
            ("Coffee", "Coffee", ""),
            ("Coffee today", "Coffee", "2026-12-26"),
            ("Tomorrow coffee", "coffee", "2026-12-27"),
            (
                "Coffee on Monday with Mira",
                "Coffee with Mira",
                "2026-12-28",
            ),
            ("Coffee tue", "Coffee", "2026-12-29"),
            ("sat, coffee", "coffee", "2027-01-02"),
            ("Sun cream shopping", "Sun cream shopping", ""),
            ("Mondays are hard", "Mondays are hard", ""),
        ],
    );
}

#[test]
fn times_are_found_in_the_text() {
    check(
        english,
        &[
            (
                "Lunch 12:30",
                "Lunch",
                "2027-02-01 12:30 – 2027-02-01 13:30",
            ),
            (
                "Lunch at 12",
                "Lunch",
                "2027-02-01 12:00 – 2027-02-01 13:00",
            ),
            (
                "Tea 5 o’clock",
                "Tea",
                "2027-02-01 05:00 – 2027-02-01 06:00",
            ),
            ("Tea fri 3pm", "Tea", "2027-01-01 15:00 – 2027-01-01 16:00"),
            ("Tea 3-5pm", "Tea", "2027-02-01 15:00 – 2027-02-01 17:00"),
            (
                "Lunch 11-1pm",
                "Lunch",
                "2027-02-01 11:00 – 2027-02-01 13:00",
            ),
            (
                "Tea 11am - 1 pm, home",
                "Tea, home",
                "2027-02-01 11:00 – 2027-02-01 13:00",
            ),
            (
                "Party today 22:00-2:00",
                "Party",
                "2026-12-26 22:00 – 2026-12-27 02:00",
            ),
            (
                "Party 23:30",
                "Party",
                "2027-02-01 23:30 – 2027-02-02 00:30",
            ),
            ("Buy 12 eggs", "Buy 12 eggs", ""),
            ("Meet 3-4 people", "Meet 3-4 people", ""),
            ("Room 25:00", "Room 25:00", ""),
        ],
    );
}

#[test]
fn german_sentences_are_understood() {
    check(
        german,
        &[
            (
                "So wie immer am Freitag um 9 Uhr",
                "So wie immer",
                "2027-01-01 09:00 – 2027-01-01 10:00",
            ),
            (
                "Zahnarzt di 8:15",
                "Zahnarzt",
                "2026-12-29 08:15 – 2026-12-29 09:15",
            ),
            ("Übung MORGEN", "Übung", "2026-12-27"),
        ],
    );
}
