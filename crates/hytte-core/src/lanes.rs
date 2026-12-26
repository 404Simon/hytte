use std::cmp::Reverse;

use jiff::civil::Date;
use serde::Serialize;
#[cfg(feature = "typescript")]
use wasm_bindgen::prelude::*;

use crate::SeenOccurrence;
use crate::span::days_between;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
pub struct Place {
    pub index: usize,
    pub lane: usize,
    pub first_column: i32,
    pub last_column: i32,
}

#[must_use]
pub fn place_in_lanes(occurrences: &[SeenOccurrence], first: Date, columns: i32) -> Vec<Place> {
    let mut visible: Vec<_> = occurrences
        .iter()
        .enumerate()
        .map(|(index, occurrence)| {
            let first_column = days_between(first, occurrence.first_day).max(0);
            let last_column = days_between(first, occurrence.last_day).min(columns - 1);
            (index, occurrence, first_column, last_column)
        })
        .filter(|(_, _, first_column, last_column)| first_column <= last_column)
        .collect();
    visible.sort_by_key(|(_, occurrence, ..)| {
        (
            !occurrence.ribbon,
            occurrence.first_day,
            Reverse(occurrence.last_day),
            occurrence.start,
        )
    });
    let mut places: Vec<Place> = Vec::with_capacity(visible.len());
    for (index, _, first_column, last_column) in visible {
        let is_taken = |lane| {
            places.iter().any(|other| {
                other.lane == lane
                    && other.first_column <= last_column
                    && other.last_column >= first_column
            })
        };
        let lane = (0..places.len())
            .find(|lane| !is_taken(*lane))
            .unwrap_or(places.len());
        places.push(Place {
            index,
            lane,
            first_column,
            last_column,
        });
    }
    places
}
