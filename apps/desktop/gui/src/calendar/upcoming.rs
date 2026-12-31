use hytte_client::Occurrence;
use hytte_client::core::Date;
use jiff::ToSpan;
use rune::{El, ScrollSpec, col, row, text};

use super::{is_on, tile};
use crate::days::{WEEK, days};
use crate::shell::Scene;
use crate::theme::{self, PANEL_RADIUS, poster};

const HEADING: f32 = 68.0;
const DAYS: i32 = WEEK * 2;

pub fn panel(scene: &Scene, width: f32, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let title = s.phrases.texts.calendar.next;
    col()
        .role("complementary")
        .label(title)
        .size(width, height)
        .clip_rounded(PANEL_RADIUS)
        .fill(p.panel)
        .child(
            row()
                .h(HEADING)
                .px(20.0)
                .items_center()
                .child(text(title).font(theme::SMALL_BOLD).color(p.soft)),
        )
        .child(list(scene, width, height - HEADING))
}

pub fn list(scene: &Scene, width: f32, height: f32) -> El {
    let s = scene.state;
    let from = s.upcoming_from();
    let sections = days(from, DAYS).filter_map(|day| {
        let events = s.upcoming.iter();
        let events: Vec<_> = if day == from {
            events.filter(|event| is_on(day, event)).collect()
        } else {
            events.filter(|event| event.seen.first_day == day).collect()
        };
        (day == from || !events.is_empty()).then(|| section(scene, day, &events))
    });
    col()
        .key(format!("upcoming-{from}"))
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
    let number = text(day.day().to_string());
    col()
        .key(format!("upcoming-day-{day}"))
        .w_full()
        .gap(8.0)
        .child(
            row()
                .gap(6.0)
                .px(4.0)
                .child(text(name).font(poster(30.0)).color(p.ink))
                .child(number.font(poster(30.0)).color(p.faint)),
        )
        .child(tile::list(scene, day, events))
}
