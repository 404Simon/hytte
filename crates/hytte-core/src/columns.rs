use std::cmp::Reverse;

use jiff::ToSpan;
use jiff::civil::{Date, DateTime, Time};
use serde::Serialize;
#[cfg(feature = "typescript")]
use wasm_bindgen::prelude::*;

use crate::SeenOccurrence;

const MINUTES_IN_DAY: i64 = 24 * 60;
const SHORTEST: i64 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Block {
    pub index: usize,
    pub from: i64,
    pub to: i64,
    pub column: usize,
    pub columns: usize,
}

#[must_use]
pub fn place_in_columns(occurrences: &[SeenOccurrence], day: Date) -> Vec<Block> {
    let midnight = day.to_datetime(Time::midnight());
    let next_midnight = midnight + 1.day();
    let minute = |moment: DateTime| {
        let minutes = moment.duration_since(midnight).as_mins();
        minutes.clamp(0, MINUTES_IN_DAY)
    };
    let mut visible: Vec<_> = occurrences
        .iter()
        .enumerate()
        .filter(
            |(
                _,
                SeenOccurrence {
                    ribbon, start, end, ..
                },
            )| {
                !ribbon && *start < next_midnight && (*start >= midnight || *end > midnight)
            },
        )
        .map(|(index, occurrence)| {
            let from = minute(occurrence.start);
            (index, from, minute(occurrence.end).max(from + SHORTEST))
        })
        .collect();
    visible.sort_by_key(|(_, from, to)| (*from, Reverse(*to)));

    let mut blocks: Vec<Block> = Vec::with_capacity(visible.len());
    let mut group = 0;
    let mut ends: Vec<i64> = Vec::new();
    for (index, from, to) in visible {
        if ends.iter().all(|end| *end <= from) {
            group = blocks.len();
            ends.clear();
        }
        let column = ends
            .iter()
            .position(|end| *end <= from)
            .unwrap_or(ends.len());
        if let Some(end) = ends.get_mut(column) {
            *end = to;
        } else {
            ends.push(to);
        }
        blocks.push(Block {
            index,
            from,
            to,
            column,
            columns: ends.len(),
        });
        for block in blocks.iter_mut().skip(group) {
            block.columns = ends.len();
        }
    }
    blocks
}
