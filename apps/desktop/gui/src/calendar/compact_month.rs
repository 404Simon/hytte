use hytte_client::Occurrence;
use hytte_client::core::Date;
use jiff::ToSpan;
use rune::{El, ScrollSpec, col, el, row, text};

use super::{is_on, nothing, tile, weekday_row};
use crate::days::{WEEK, days, is_same_month, weeks_of_month};
use crate::shell::Scene;
use crate::state::State;
use crate::theme::{Tones, poster};
use crate::widgets::{day_number, pressable};

const SIDE: f32 = 8.0;
const WEEKDAYS: f32 = 24.0;
const GRID_SHARE: f32 = 0.53;
const DOTS: usize = 4;

pub fn view(scene: &Scene, width: f32, height: f32) -> El {
    let grid = width * GRID_SHARE;
    let weeks = weeks_of_month(scene.state.day);
    let column = (grid - SIDE * 2.0) / 7.0;
    let count = u8::try_from(weeks.len()).map_or(1.0, f32::from);
    let cell_height = (height - WEEKDAYS - SIDE) / count;
    let month = col()
        .w(grid)
        .px(SIDE)
        .child(
            weekday_row(scene, column)
                .h(WEEKDAYS)
                .pl(column / 2.0 - 12.0),
        )
        .children(weeks.into_iter().map(|first| {
            row().children(days(first, WEEK).map(|day| cell(scene, day).size(column, cell_height)))
        }));
    row()
        .size(width, height)
        .child(month)
        .child(next_days(scene, width - grid, height))
}

fn cell(scene: &Scene, day: Date) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let is_shown = day == s.day;
    let ink = if is_same_month(day, s.day) {
        p.ink
    } else {
        p.faint
    };
    let events = s.occurrences.iter().filter(|event| is_on(day, event));
    let dots = events.take(DOTS).map(|event| {
        el().size(if event.seen.ribbon { 12.0 } else { 6.0 }, 6.0)
            .radius(3.0)
            .fill(Tones::new(p, &event.source.calendar).bar)
    });
    let label = s.phrases.dates.long_day(day);
    pressable(col().key(format!("day-{day}")), "button", label)
        .a11y_selected(is_shown)
        .items_center()
        .gap(2.0)
        .pt(4.0)
        .radius(16.0)
        .fill(if is_shown { p.raised } else { p.panel })
        .hover_fill(p.raised)
        .child(day_number(p, day, s.today(), ink))
        .child(row().h(6.0).gap(3.0).children(dots))
        .on_press(move |s: &mut State| s.show(day))
}

fn next_days(scene: &Scene, width: f32, height: f32) -> El {
    let s = scene.state;
    let starting_on = |day: Date| {
        let events = s.occurrences.iter();
        events.filter(move |event| event.seen.first_day == day)
    };
    let sections = days(s.day, WEEK).filter_map(|day| {
        let events: Vec<_> = if day == s.day {
            let events = s.occurrences.iter();
            events.filter(|event| is_on(day, event)).collect()
        } else {
            starting_on(day).collect()
        };
        (day == s.day || !events.is_empty()).then(|| section(scene, day, &events))
    });
    col()
        .key("next-days")
        .role("region")
        .label(s.phrases.texts.calendar.events)
        .size(width, height)
        .px(16.0)
        .pb(24.0)
        .gap(20.0)
        .scroll(ScrollSpec::default())
        .children(sections)
}

fn section(scene: &Scene, day: Date, events: &[&Occurrence]) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let today = s.today();
    let is_named = day == today || day == today + 1.day();
    let name = if is_named {
        s.phrases.day_name(day, today)
    } else {
        s.phrases.dates.weekday(day)
    };
    col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .gap(6.0)
                .px(4.0)
                .child(text(name).font(poster(30.0)).color(p.ink))
                .child(
                    text(day.day().to_string())
                        .font(poster(30.0))
                        .color(p.faint),
                ),
        )
        .children(
            events
                .is_empty()
                .then(|| nothing(p, s.phrases.texts.calendar.nothing)),
        )
        .children(events.iter().map(|event| tile::view(scene, event)))
}
