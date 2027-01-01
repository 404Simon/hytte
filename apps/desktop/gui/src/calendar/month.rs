use hytte_client::Occurrence;
use hytte_client::core::Date;
use hytte_client::core::Place;
use rune::{El, Tx, col, el, text};

use super::lanes::{lanes_of, raise};
use super::{chip, is_on, weekday_row};
use crate::days::{WEEK, days, is_same_month, weeks_of_month};
use crate::editor::start_creating;
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme;
use crate::widgets::{day_number, pressable};

const SIDE: f32 = 14.0;
const WEEKDAYS: f32 = 24.0;
const BOTTOM: f32 = 12.0;
const DAY: f32 = 45.0;
const MORE: f32 = 24.0;

pub fn view(scene: &Scene, width: f32, height: f32) -> El {
    let weeks = weeks_of_month(scene.state.day);
    let column = (width - SIDE * 2.0) / 7.0;
    let count = u8::try_from(weeks.len()).map_or(1.0, f32::from);
    let week_height = (height - WEEKDAYS - BOTTOM) / count;
    col()
        .size(width, height)
        .child(weekday_row(scene, column).h(WEEKDAYS).px(SIDE * 2.0))
        .children(
            weeks
                .into_iter()
                .map(|first| week(scene, first, column, week_height).ml(SIDE)),
        )
}

fn week(scene: &Scene, first: Date, column: f32, height: f32) -> El {
    let s = scene.state;
    let last = days(first, WEEK).last().unwrap_or(first);
    let shown: Vec<&Occurrence> = s
        .occurrences
        .iter()
        .filter(|event| event.seen.first_day <= last && first <= event.seen.last_day)
        .collect();
    let mut places = lanes_of(&shown, first, WEEK);
    let room = height - DAY;
    let lanes = places.iter().map(|place| place.lane + 1).max().unwrap_or(0);
    let visible = if lanes > lanes_in(room) {
        lanes_in(room - MORE)
    } else {
        lanes
    };
    if let Some(opened) = &s.opened
        && let Some(last_lane) = visible.checked_sub(1)
    {
        raise(&mut places, &shown, opened.id(), last_lane);
    }
    let chips = places
        .iter()
        .filter(|place| place.lane < visible)
        .filter_map(|place| {
            let occurrence = shown.get(place.index)?;
            let top = DAY + lane_top(place.lane);
            let chip = chip::view(scene, occurrence, place, first, WEEK, column);
            Some(el().absolute(0.0, top).h(0.0).child(chip))
        });
    let more = (0..WEEK).zip(days(first, WEEK)).filter_map(|(index, day)| {
        let hidden = hidden_on(&places, index, visible);
        (hidden > 0).then(|| {
            more(scene, day, hidden)
                .absolute(chip::at(index, column) + 6.0, DAY + lane_top(visible))
        })
    });
    el().size(column * 7.0, height)
        .children(
            (0..WEEK)
                .zip(days(first, WEEK))
                .map(|(index, day)| cell(scene, day, index, column, height)),
        )
        .children(chips)
        .children(more)
}

fn hidden_on(places: &[Place], column: i32, visible: usize) -> usize {
    places
        .iter()
        .filter(|place| place.lane >= visible)
        .filter(|place| place.first_column <= column && column <= place.last_column)
        .count()
}

fn cell(scene: &Scene, day: Date, index: i32, column: f32, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let ink = if is_same_month(day, s.day) && index < 5 {
        p.ink
    } else {
        p.faint
    };
    let label = s.phrases.dates.long_day(day);
    pressable(el().key(format!("day-{day}")), "button", label)
        .absolute(chip::at(index, column) + 2.0, 0.0)
        .size(column - 4.0, height - 3.0)
        .padding(4.0)
        .radius(16.0)
        .hover_fill(p.raised)
        .child(day_number(p, day, s.today(), ink))
        .on_press(move |s: &mut State, tx: &mut Tx| open(s, day, tx))
}

fn more(scene: &Scene, day: Date, hidden: usize) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = &s.phrases.texts.calendar;
    let label = hytte_texts::fill(texts.more, &[("count", &hidden.to_string())]);
    let content = text(label.clone()).font(theme::TINY_STRONG).color(p.soft);
    pressable(el().key(format!("more-{day}")), "button", label)
        .h(MORE)
        .px(8.0)
        .hover_group()
        .child(content.group_color(p.ink))
        .on_press(move |s: &mut State, tx: &mut Tx| open(s, day, tx))
}

pub fn open(s: &mut State, day: Date, tx: &mut Tx) {
    if s.occurrences.iter().any(|event| is_on(day, event)) {
        s.dialog = Some(Dialog::Day(day));
    } else {
        start_creating(s, day, None, tx);
    }
}

fn lanes_in(room: f32) -> usize {
    (1..=u8::MAX)
        .take_while(|lanes| f32::from(*lanes) * chip::LANE <= room)
        .count()
}

pub fn lane_top(lane: usize) -> f32 {
    u8::try_from(lane).map_or(0.0, f32::from) * chip::LANE
}
