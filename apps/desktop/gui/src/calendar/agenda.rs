use std::collections::BTreeMap;

use hytte_client::Occurrence;
use hytte_client::core::Date;
use rune::{El, ScrollSpec, col, row, text};

use super::{nothing, tile};
use crate::shell::Scene;
use crate::theme::{self, poster};

const SIDE: f32 = 28.0;
const GAP: f32 = 48.0;
const TWO_COLUMNS_FROM: f32 = 896.0;
const DATE: f32 = 92.0;

pub fn view(scene: &Scene, width: f32, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let mut by_day: BTreeMap<Date, Vec<&Occurrence>> = BTreeMap::new();
    for occurrence in &s.occurrences {
        let day = occurrence.seen.first_day.max(s.day);
        by_day.entry(day).or_default().push(occurrence);
    }
    let days: Vec<_> = by_day.into_iter().collect();
    let inner = width - SIDE * 2.0;
    let (columns, column) = if inner < TWO_COLUMNS_FROM {
        (1, inner)
    } else {
        (2, (inner - GAP) / 2.0)
    };
    let texts = &s.phrases.texts.calendar;
    col()
        .role("region")
        .label(texts.views.agenda)
        .size(width, height)
        .px(SIDE)
        .pb(28.0)
        .scroll(ScrollSpec::default())
        .children(
            days.is_empty()
                .then(|| nothing(p, texts.nothing).key("nothing")),
        )
        .children(days.chunks(columns).enumerate().map(|(index, chunk)| {
            row().key(format!("days-{index}")).gap(GAP).children(
                chunk
                    .iter()
                    .map(|(day, events)| agenda_day(scene, *day, events).w(column)),
            )
        }))
}

fn agenda_day(scene: &Scene, day: Date, events: &[&Occurrence]) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let is_today = day == s.today();
    let (ink, name) = if is_today {
        (p.accent_text, s.phrases.texts.calendar.today.to_owned())
    } else {
        (p.ink, s.phrases.dates.short_weekday(day))
    };
    row()
        .key(format!("agenda-{day}"))
        .py(12.0)
        .gap(14.0)
        .child(
            col()
                .w(DATE)
                .child(text(day.day().to_string()).font(poster(52.0)).color(ink))
                .child(text(name).font(theme::SMALL_STRONG).color(ink)),
        )
        .child(
            col()
                .grow(1.0)
                .w(0.0)
                .gap(8.0)
                .children(events.iter().map(|event| tile::view(scene, event))),
        )
}
