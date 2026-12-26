#![expect(clippy::unwrap_used, reason = "a failing test helper should panic")]

use hytte_core::{Date, Occurrence, SeenOccurrence, place_in_columns};
use proptest::prelude::*;
use serde_json::json;

const DAY: &str = "2026-12-14";

fn day() -> Date {
    DAY.parse().unwrap()
}

fn timed(start: &str, end: &str) -> SeenOccurrence {
    let at = |local| json!({"local": local, "zone": "Europe/Berlin"});
    Occurrence {
        date: day(),
        span: serde_json::from_value(json!({"kind": "timed", "start": at(start), "end": at(end)}))
            .unwrap(),
    }
    .seen_from(&"Europe/Berlin".parse().unwrap())
}

fn today(start: &str, end: &str) -> SeenOccurrence {
    timed(&format!("{DAY}T{start}:00"), &format!("{DAY}T{end}:00"))
}

fn placed(occurrences: &[SeenOccurrence]) -> Vec<(usize, i64, i64, usize, usize)> {
    place_in_columns(occurrences, day())
        .into_iter()
        .map(|block| {
            (
                block.index,
                block.from,
                block.to,
                block.column,
                block.columns,
            )
        })
        .collect()
}

#[test]
fn overlapping_events_share_the_width_and_others_keep_it() {
    let occurrences = [
        today("09:00", "12:00"),
        today("10:00", "11:00"),
        today("11:00", "11:30"),
        today("12:00", "13:00"),
    ];
    assert_eq!(
        placed(&occurrences),
        [
            (0, 540, 720, 0, 2),
            (1, 600, 660, 1, 2),
            (2, 660, 690, 1, 2),
            (3, 720, 780, 0, 1),
        ]
    );
}

#[test]
fn events_past_midnight_are_cut_at_the_day() {
    let occurrences = [
        timed("2026-12-13T22:00:00", "2026-12-14T01:00:00"),
        timed("2026-12-14T23:00:00", "2026-12-15T02:00:00"),
        timed("2026-12-13T20:00:00", "2026-12-14T00:00:00"),
        timed("2026-12-15T00:00:00", "2026-12-15T01:00:00"),
    ];
    assert_eq!(
        placed(&occurrences),
        [(0, 0, 60, 0, 1), (1, 1380, 1440, 0, 1)]
    );
}

#[test]
fn short_events_stay_readable() {
    assert_eq!(placed(&[today("09:00", "09:00")]), [(0, 540, 565, 0, 1)]);
}

proptest! {
    #[test]
    fn blocks_never_cover_each_other(
        events in prop::collection::vec((0..24_i8, 0..60_i8, 0..300_i64), 0..15),
    ) {
        let occurrences: Vec<_> = events
            .iter()
            .map(|(hour, minute, length)| {
                let start = day().at(*hour, *minute, 0, 0);
                let end = start + jiff::Span::new().minutes(*length);
                timed(&start.to_string(), &end.to_string())
            })
            .collect();
        let blocks = place_in_columns(&occurrences, day());
        prop_assert_eq!(blocks.len(), occurrences.len());
        for (position, block) in blocks.iter().enumerate() {
            prop_assert!(block.column < block.columns);
            for other in blocks.iter().skip(position + 1) {
                let overlap = block.from < other.to && other.from < block.to;
                if overlap {
                    prop_assert_ne!(block.column, other.column);
                    prop_assert_eq!(block.columns, other.columns);
                }
            }
        }
    }
}
