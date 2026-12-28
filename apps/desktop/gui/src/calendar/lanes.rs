use hytte_client::core::{Date, Place, SeenOccurrence, place_in_lanes};
use hytte_client::{Occurrence, OccurrenceId};

pub fn lanes_of(occurrences: &[&Occurrence], first: Date, columns: i32) -> Vec<Place> {
    let seen: Vec<SeenOccurrence> = occurrences
        .iter()
        .map(|occurrence| occurrence.seen.clone())
        .collect();
    place_in_lanes(&seen, first, columns)
}

pub fn raise(
    places: &mut [Place],
    occurrences: &[&Occurrence],
    opened: OccurrenceId,
    last_lane: usize,
) {
    let id_of = |place: &Place| {
        let occurrence = occurrences.get(place.index)?;
        Some(occurrence.id())
    };
    let mut related: Vec<_> = places
        .iter()
        .filter(|place| place.lane >= last_lane)
        .filter_map(|place| Some((id_of(place)?, place.index)))
        .filter(|(id, _)| id.event == opened.event)
        .collect();
    related.sort_by_key(|(id, _)| *id == opened);
    for (_, index) in related {
        swap_into(places, index, last_lane);
    }
}

fn swap_into(places: &mut [Place], index: usize, last_lane: usize) {
    let buried = places
        .iter()
        .find(|place| place.index == index && place.lane > last_lane);
    let Some((lane, columns)) =
        buried.map(|place| (place.lane, place.first_column..=place.last_column))
    else {
        return;
    };
    for place in places {
        if place.index == index {
            place.lane = last_lane;
        } else if place.lane == last_lane
            && place.first_column <= *columns.end()
            && *columns.start() <= place.last_column
        {
            place.lane = lane;
        }
    }
}
