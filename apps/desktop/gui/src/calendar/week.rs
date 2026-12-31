use hytte_client::Occurrence;
use hytte_client::core::{Block, Date, SeenOccurrence, place_in_columns};
use hytte_texts::fill;
use jiff::ToSpan;
use jiff::civil::{DateTime, Time};
use rune::{El, PointerEvent, ScrollSpec, Tx, col, el, row, text};

use super::lanes::lanes_of;
use super::{chip, month, tones};
use crate::days::days;
use crate::editor::start_creating;
use crate::shell::Scene;
use crate::state::State;
use crate::theme::{self, poster, tabular};
use crate::widgets::pressable;

const HOUR: f32 = 56.0;
const MORNING: f32 = 7.5;
const HOURS: f32 = 52.0;
const RIGHT: f32 = 14.0;
const DAY_NAMES: f32 = 40.0;
const MOST_ALL_DAY: f32 = 116.0;
const SCROLLER: &str = "week";

pub fn view(scene: &Scene, width: f32, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let (first, count) = s.week(s.day);
    let columns = i16::try_from(count).map_or(1.0, f32::from);
    let column = (width - HOURS - RIGHT) / columns;
    let (all_day_height, all_day) = all_day(scene, first, count, column);
    let names = row()
        .h(DAY_NAMES)
        .pl(HOURS)
        .children(days(first, count).map(|day| day_name(scene, day).w(column)));
    let hours = (1_u8..24).map(|hour| {
        let time = first.at(i8::try_from(hour).unwrap_or_default(), 0, 0, 0);
        text(s.phrases.dates.time(time))
            .font(tabular(theme::TINY))
            .color(p.faint)
            .align(rune::Align::End)
            .w(HOURS - 8.0)
            .absolute(0.0, f32::from(hour) * HOUR - 8.0)
    });
    let day_columns = (0..count).zip(days(first, count)).map(|(index, day)| {
        day_column(scene, day, column).absolute(HOURS + chip::at(index, column), 0.0)
    });
    let grid = el()
        .size(width - RIGHT, HOUR * 24.0)
        .on_any_press(|s: &mut State, _, at: PointerEvent, _| s.pressed_at = Some(at.y))
        .children(hours)
        .children(day_columns);
    col()
        .size(width, height)
        .child(names)
        .children(all_day)
        .child(
            col()
                .key(SCROLLER)
                .role("region")
                .label(s.phrases.texts.calendar.views.week)
                .size(width, height - DAY_NAMES - all_day_height)
                .scroll(ScrollSpec::default())
                .on_mount(|_: &mut State, tx: &mut Tx| {
                    tx.scroll_to_instant(SCROLLER, 0.0, MORNING * HOUR);
                })
                .child(grid),
        )
}

fn day_name(scene: &Scene, day: Date) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let (number, name) = if day == s.today() {
        (p.accent_text, p.accent_text)
    } else {
        (p.ink, p.faint)
    };
    row()
        .items_end()
        .gap(6.0)
        .px(8.0)
        .pb(8.0)
        .child(text(day.day().to_string()).font(poster(32.0)).color(number))
        .child(
            text(s.phrases.dates.short_weekday(day))
                .font(theme::SMALL_STRONG)
                .color(name),
        )
}

fn all_day(scene: &Scene, first: Date, count: i32, column: f32) -> (f32, Option<El>) {
    let ribbons: Vec<&Occurrence> = scene
        .state
        .occurrences
        .iter()
        .filter(|occurrence| occurrence.seen.ribbon)
        .collect();
    let places = lanes_of(&ribbons, first, count);
    let Some(lanes) = places.iter().map(|place| place.lane + 1).max() else {
        return (0.0, None);
    };
    let height = month::lane_top(lanes) + 5.0;
    let shown = height.min(MOST_ALL_DAY);
    let chips = places.iter().filter_map(|place| {
        let occurrence = ribbons.get(place.index)?;
        let chip = chip::view(scene, occurrence, place, first, count, column);
        Some(
            el().absolute(0.0, month::lane_top(place.lane))
                .h(0.0)
                .child(chip),
        )
    });
    let width = chip::at(count, column);
    let content = el().size(width, height).children(chips);
    let lanes = col()
        .key("all-day")
        .ml(HOURS)
        .size(width, shown)
        .scroll(ScrollSpec::default())
        .child(content);
    (shown, Some(lanes))
}

fn day_column(scene: &Scene, day: Date, width: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let is_today = day == s.today();
    let seen: Vec<SeenOccurrence> = s
        .occurrences
        .iter()
        .map(|occurrence| occurrence.seen.clone())
        .collect();
    let inner = width - 8.0;
    let blocks = place_in_columns(&seen, day);
    let blocks = blocks.iter().filter_map(|block| {
        let occurrence = s.occurrences.get(block.index)?;
        Some(time_block(scene, occurrence, block, day, inner))
    });
    let long_day = s.phrases.dates.long_day(day);
    let label = fill(s.phrases.texts.editor.create_on, &[("day", &long_day)]);
    let create = pressable(el().key(format!("create-{day}")), "button", label)
        .absolute(4.0, 0.0)
        .size(inner, HOUR * 24.0)
        .radius(16.0)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            let start = s.pressed_at.take().map(|at| half_hour_at(day, at));
            start_creating(s, day, start, tx);
        });
    let background = p.accent.alpha(if is_today { 0.07 } else { 0.0 });
    let mut column = el()
        .size(width, HOUR * 24.0)
        .px(4.0)
        .child(create.fill(background))
        .children(blocks);
    if is_today {
        let now = s.now.time();
        let minutes = f32::from(now.hour()) * 60.0 + f32::from(now.minute());
        column = column.child(now_line(p.accent, minutes / 60.0 * HOUR, inner));
    }
    column
}

fn half_hour_at(day: Date, at: f32) -> DateTime {
    let halves = (0_i32..48).rev().find(|half| half_top(*half) <= at);
    let minutes = halves.unwrap_or_default() * 30;
    day.to_datetime(Time::midnight()) + minutes.minutes()
}

fn half_top(half: i32) -> f32 {
    i16::try_from(half).map_or(0.0, f32::from) * HOUR / 2.0
}

fn now_line(color: rune::Color, top: f32, width: f32) -> El {
    el().absolute(4.0, top)
        .size(width, 2.5)
        .radius(1.25)
        .fill(color)
        .child(
            el().absolute(-6.0, -4.25)
                .size(11.0, 11.0)
                .radius(5.5)
                .fill(color),
        )
}

fn time_block(scene: &Scene, occurrence: &Occurrence, block: &Block, day: Date, width: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let tones = tones(scene, occurrence);
    let id = occurrence.id();
    let title = s.phrases.title(occurrence);
    let hours = |minutes: i64| i16::try_from(minutes).map_or(0.0, f32::from) / 60.0;
    let share = width / narrow(block.columns);
    let minutes = block.to - block.from;
    let seen = &occurrence.seen;
    let detail = |content: String| {
        text(content)
            .font(tabular(theme::TINY_STRONG))
            .color(tones.soft)
            .truncate()
    };
    let times = (minutes >= 60).then(|| detail(s.phrases.times(seen)));
    let place = (minutes >= 90).then(|| detail(occurrence.wording.location.clone()));
    pressable(col().key(format!("block-{id}-{day}")), "button", title)
        .absolute(4.0 + narrow(block.column) * share, hours(block.from) * HOUR)
        .size(share, hours(minutes) * HOUR - 2.0)
        .px(10.0)
        .py(if minutes < 45 { 2.0 } else { 8.0 })
        .gap(2.0)
        .clip_rounded(13.0)
        .fill(tones.slab)
        .hover_fill(tones.slab.mix(tones.bar, 0.12))
        .border(2.0, p.panel)
        .child(
            text(title)
                .font(poster(if minutes < 30 { 16.0 } else { 22.0 }))
                .color(tones.ink)
                .wrap()
                .max_lines(if minutes < 75 { 1 } else { 3 }),
        )
        .children(times)
        .children(place)
        .on_press(move |s: &mut State| s.open(id))
}

fn narrow(columns: usize) -> f32 {
    u8::try_from(columns).map_or(1.0, f32::from)
}
