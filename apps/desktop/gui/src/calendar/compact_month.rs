use hytte_client::core::Date;
use rune::{El, Tx, col, el, row};

use super::{is_on, month, upcoming, weekday_row};
use crate::days::{WEEK, days, is_same_month, weeks_of_month};
use crate::shell::Scene;
use crate::state::State;
use crate::theme::Tones;
use crate::widgets::{day_number, pressable};

const SIDE: f32 = 8.0;
const WEEKDAYS: f32 = 24.0;
const DOTS: usize = 4;
const LOW_CELL: f32 = 50.0;
const GAP: f32 = 16.0;

pub fn view(scene: &Scene, width: f32, height: f32) -> El {
    let weeks = weeks_of_month(scene.state.day);
    let column = (width - SIDE * 2.0) / 7.0;
    let count = u8::try_from(weeks.len()).map_or(1.0, f32::from);
    let (cell_height, upcoming) = if scene.has_agenda {
        ((height - WEEKDAYS - SIDE) / count, None)
    } else {
        let rest = height - WEEKDAYS - LOW_CELL * count - GAP;
        (LOW_CELL, Some(upcoming::list(scene, width, rest).mt(GAP)))
    };
    let weeks = weeks.into_iter().map(|first| {
        row()
            .px(SIDE)
            .children(days(first, WEEK).map(|day| cell(scene, day).size(column, cell_height)))
    });
    col()
        .size(width, height)
        .child(
            weekday_row(scene, column)
                .h(WEEKDAYS)
                .pl(SIDE + column / 2.0 - 12.0),
        )
        .children(weeks)
        .children(upcoming)
}

fn cell(scene: &Scene, day: Date) -> El {
    let Scene {
        state: s,
        palette: p,
        has_agenda,
        ..
    } = scene;
    let has_agenda = *has_agenda;
    let is_shown = !has_agenda && day == s.day;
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
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if has_agenda {
                month::open(s, day, tx);
            } else {
                s.show(day);
            }
        })
}
