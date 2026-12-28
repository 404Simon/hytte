use hytte_client::Occurrence;
use hytte_client::core::{Date, Place};
use jiff::ToSpan;
use rune::{Color, El, el, row, text};

use super::{is_past, is_related, tones};
use crate::shell::Scene;
use crate::state::State;
use crate::theme;
use crate::widgets::pressable;

pub const HEIGHT: f32 = 26.0;
pub const LANE: f32 = 29.0;
const RADIUS: f32 = 9.0;
const INSET: f32 = 6.0;
const OVERHANG: f32 = 14.0;
const TIME_FROM: f32 = 136.0;

pub fn view(
    scene: &Scene,
    occurrence: &Occurrence,
    place: &Place,
    first: Date,
    columns: i32,
    column: f32,
) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let seen = &occurrence.seen;
    let tones = tones(scene, occurrence);
    let starts_before = seen.first_day < first;
    let ends_after = seen.last_day >= first + columns.days();
    let left = at(place.first_column, column) + if starts_before { -OVERHANG } else { INSET };
    let right = at(place.last_column + 1, column) + if ends_after { OVERHANG } else { -INSET };
    let id = occurrence.id();
    let is_opened = s.opened.as_ref().is_some_and(|opened| opened.id() == id);
    let title = s.phrases.title(occurrence);
    let (fill, hover, ink) = if seen.ribbon {
        (tones.slab, tones.slab.mix(tones.bar, 0.12), tones.ink)
    } else {
        let ink = if is_past(occurrence, s.now) && !is_related(s, occurrence) {
            p.faint
        } else {
            p.ink
        };
        let fill = if is_opened {
            tones.slab
        } else {
            Color::TRANSPARENT
        };
        (fill, tones.slab.alpha(0.55), ink)
    };
    let corner = |cut: bool| if cut { 0.0 } else { RADIUS };
    let shape = [
        corner(starts_before),
        corner(ends_after),
        corner(ends_after),
        corner(starts_before),
    ];
    let mut chip = pressable(row().key(format!("chip-{id}-{first}")), "button", title)
        .a11y_selected(is_opened)
        .absolute(left, 0.0)
        .size(right - left, HEIGHT)
        .items_center()
        .gap(6.0)
        .px(if seen.ribbon { 10.0 } else { 4.0 })
        .clip_corners(shape)
        .fill(fill)
        .hover_fill(hover)
        .on_press(move |s: &mut State| s.open(id));
    if starts_before {
        chip = chip.pl(22.0);
    }
    if !seen.ribbon {
        chip = chip.child(el().size(4.0, 16.0).radius(2.0).fill(tones.bar));
    }
    chip = chip.child(
        text(title)
            .font(theme::CHIP)
            .color(ink)
            .truncate()
            .grow(1.0)
            .w(0.0),
    );
    if !seen.ribbon && right - left >= TIME_FROM {
        chip = chip.child(
            text(s.phrases.dates.time(seen.start))
                .font(theme::tabular(theme::TINY))
                .color(ink),
        );
    }
    chip
}

pub fn at(column: i32, width: f32) -> f32 {
    i16::try_from(column).map_or(0.0, f32::from) * width
}
