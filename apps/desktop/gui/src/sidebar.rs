use std::sync::Arc;

use hytte_client::Project;
use hytte_client::types::Calendar;
use hytte_texts::{fill, start_of_week, week_of};
use rune::{El, ScrollSpec, col, el, row, text};

use crate::days::{WEEK, days, is_same_month, weeks_of_month};
use crate::icons::Icon;
use crate::logo::{logo, mark};
use crate::shell::Scene;
use crate::state::{State, View};
use crate::theme::{self, Palette, Tones};
use crate::widgets::pressable;

const WIDE_FROM: f32 = 1000.0;
const WIDE: f32 = 264.0;
const RAIL: f32 = 76.0;
const SIDE: f32 = 16.0;
const RAIL_ITEM: f32 = 52.0;
const DAY: f32 = (WIDE - SIDE * 2.0) / 7.0;

pub fn is_wide(window: f32) -> bool {
    window >= WIDE_FROM
}

pub fn width(window: f32) -> f32 {
    if is_wide(window) { WIDE } else { RAIL }
}

pub fn view(scene: &Scene, window: f32) -> El {
    if is_wide(window) {
        sidebar(scene)
    } else {
        rail(scene)
    }
}

fn rail(scene: &Scene) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let views = View::ALL.map(|view| {
        let icon = match view {
            View::Month => Icon::Calendar,
            View::Week => Icon::Week,
            View::Agenda => Icon::Agenda,
        };
        let label = view.label(s.phrases.texts);
        let is_shown = s.view == view;
        let (fill, ink) = if is_shown {
            (p.hover, p.ink)
        } else {
            (p.side, p.soft)
        };
        pressable(el().key(format!("rail-{label}")), "tab", label)
            .help(label)
            .a11y_selected(is_shown)
            .size(RAIL_ITEM, RAIL_ITEM)
            .center()
            .radius(18.0)
            .fill(fill)
            .hover_fill(p.hover)
            .child(icon.draw(22.0).color(ink))
            .on_press(move |s: &mut State| s.switch_to(view))
    });
    col()
        .w(RAIL)
        .h_full()
        .py(8.0)
        .gap(8.0)
        .items_center()
        .child(mark(p).mb(12.0))
        .children(views)
}

fn sidebar(scene: &Scene) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let projects = s.data.copy.listed_projects();
    let groups = projects.iter().map(|project| project_group(s, p, project));
    col()
        .w(WIDE)
        .h_full()
        .px(SIDE)
        .py(8.0)
        .gap(24.0)
        .child(logo(p))
        .child(mini_month(s, p))
        .child(
            col()
                .key("projects")
                .role("navigation")
                .label(s.phrases.texts.projects.title)
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(16.0)
                .scroll(ScrollSpec::default())
                .children(groups),
        )
}

fn mini_month(s: &State, p: &Palette) -> El {
    let letters = week_of(s.today()).map(|day| {
        let name = s.phrases.dates.short_weekday(day);
        let letter: String = name.chars().take(1).collect();
        el().size(DAY, 24.0)
            .center()
            .child(text(letter).font(theme::TINY_STRONG).color(p.faint))
    });
    let shown_week = (s.view == View::Week).then(|| start_of_week(s.day));
    let weeks = weeks_of_month(s.day).into_iter().map(|first| {
        let is_shown = shown_week == Some(first);
        let fill = if is_shown { p.ink.alpha(0.15) } else { p.side };
        row()
            .radius(DAY / 2.0)
            .fill(fill)
            .children(days(first, WEEK).map(|day| {
                let is_today = day == s.today();
                let ink = if is_today {
                    p.on_accent
                } else if is_shown {
                    p.ink
                } else if is_same_month(day, s.day) {
                    p.soft
                } else {
                    p.faint
                };
                let label = s.phrases.dates.long_day(day);
                pressable(el().key(format!("mini-{day}")), "button", label)
                    .size(DAY, DAY)
                    .center()
                    .radius(DAY / 2.0)
                    .fill(if is_today {
                        p.accent
                    } else {
                        p.accent.alpha(0.0)
                    })
                    .hover_fill(if is_today { p.accent } else { p.hover })
                    .child(
                        text(day.day().to_string())
                            .font(theme::tabular(theme::TINY_STRONG))
                            .color(ink),
                    )
                    .on_press(move |s: &mut State| s.show(day))
            }))
    });
    col().child(row().children(letters)).children(weeks)
}

fn project_group(s: &State, p: &Palette, project: &Arc<Project>) -> El {
    let id = project.id();
    let texts = &s.phrases.texts.sidebar;
    let name = s.phrases.project_name(project);
    let preferences = &s.data.preferences;
    let is_folded = preferences.folded_projects.contains(&id);
    let calendars: Vec<_> = project
        .calendars
        .iter()
        .map(|calendar| calendar.id)
        .collect();
    let is_shown = calendars.iter().any(|id| preferences.shows(*id));
    let fold_label = fill(texts.calendars_of, &[("project", name)]);
    let chevron = if is_folded {
        Icon::ChevronRight
    } else {
        Icon::ChevronDown
    };
    let title = pressable(row().key(format!("fold-{id}")), "button", fold_label)
        .grow(1.0)
        .w(0.0)
        .h(32.0)
        .px(10.0)
        .gap(10.0)
        .items_center()
        .child(chevron.draw(14.0).color(p.faint))
        .child(
            text(name)
                .font(theme::SMALL_BOLD)
                .color(p.ink)
                .truncate()
                .grow(1.0)
                .w(0.0),
        )
        .on_press(move |s: &mut State| s.change_preferences(|device| device.toggle_folded(id)));
    let eye = if is_shown { Icon::Eye } else { Icon::EyeOff };
    let show_label = fill(texts.show, &[("project", name)]);
    let visibility = pressable(el().key(format!("show-{id}")), "switch", show_label.clone())
        .help(show_label)
        .checked(is_shown)
        .size(28.0, 32.0)
        .center()
        .child(
            eye.draw(theme::SMALL_ICON)
                .color(p.side.alpha(0.0))
                .group_color(p.soft),
        )
        .on_press(move |s: &mut State| {
            let calendars = calendars.clone();
            s.change_preferences(|device| device.show(calendars, !is_shown));
        });
    let header = row()
        .w_full()
        .radius(12.0)
        .hover_group()
        .hover_fill(p.hover)
        .child(title)
        .child(visibility);
    let rows = project
        .calendars
        .iter()
        .filter(|_| !is_folded)
        .map(|calendar| calendar_row(s, p, calendar));
    col().w_full().gap(2.0).child(header).children(rows)
}

fn calendar_row(s: &State, p: &Palette, calendar: &Calendar) -> El {
    let id = calendar.id;
    let name = calendar.name.as_str();
    let is_shown = s.data.preferences.shows(id);
    let bar = Tones::new(p, calendar).bar;
    let (fill, ink) = if is_shown {
        (bar, p.soft)
    } else {
        (bar.alpha(0.0), p.faint)
    };
    pressable(row().key(format!("calendar-{id}")), "checkbox", name)
        .checked(is_shown)
        .w_full()
        .h(34.0)
        .px(10.0)
        .gap(12.0)
        .items_center()
        .radius(12.0)
        .hover_fill(p.hover)
        .child(
            el().size(14.0, 14.0)
                .radius(5.0)
                .fill(fill)
                .border(2.0, bar),
        )
        .child(
            text(name)
                .font(theme::BODY)
                .color(ink)
                .truncate()
                .grow(1.0)
                .w(0.0),
        )
        .on_press(move |s: &mut State| {
            s.change_preferences(|device| device.show([id], !is_shown));
        })
        .on_double_press(move |s: &mut State| {
            let copy = Arc::clone(&s.data.copy);
            s.change_preferences(|device| device.toggle_only(&copy, id));
        })
}
