use std::sync::Arc;

use hytte_client::Project;
use hytte_client::types::{Calendar, ProjectId};
use hytte_texts::{fill, start_of_week};
use rune::{Color, El, ScrollSpec, Tx, col, el, row, text};

use crate::editor::start_creating;
use crate::icons::Icon;
use crate::logo::{logo, mark};
use crate::month_grid::{self, month_grid};
use crate::order::{self, Item};
use crate::pages::Page;
use crate::shell::Scene;
use crate::state::{State, View};
use crate::theme::{self, Palette, Tones};
use crate::widgets::{badge, pressable, round_button};
use crate::{new_project, search};

const WIDE_FROM: f32 = 1000.0;
const WIDE: f32 = 264.0;
const RAIL: f32 = 76.0;
const SIDE: f32 = 16.0;
const RAIL_ITEM: f32 = 52.0;
const SEARCH: &str = "search";
const FOLD: f32 = 32.0;
const BADGE_OFFSET: f32 = 12.0;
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
    let label = s.phrases.texts.editor.create;
    let create = pressable(el().key("create"), "button", label)
        .help(label)
        .size(RAIL_ITEM, RAIL_ITEM)
        .center()
        .radius(18.0)
        .fill(p.accent)
        .hover_fill(p.accent.mix(Color::WHITE, 0.08))
        .press_scale(0.95)
        .child(Icon::Plus.draw(22.0).color(p.on_accent))
        .on_press(|s: &mut State, tx: &mut Tx| start_creating(s, s.day, None, tx));
    let label = s.phrases.texts.search.title;
    let search = pressable(el().key(SEARCH), "button", label)
        .help(label)
        .size(RAIL_ITEM, RAIL_ITEM)
        .center()
        .radius(18.0)
        .hover_fill(p.hover)
        .child(Icon::Search.draw(22.0).color(p.soft))
        .on_press(search::open);
    let views = View::ALL.map(|view| {
        let icon = match view {
            View::Month => Icon::Calendar,
            View::Week => Icon::Week,
            View::Agenda => Icon::Agenda,
        };
        let label = view.label(s.phrases.texts);
        let is_shown = s.view == view && s.pages.is_empty();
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
        .child(home(s, mark(p)).mb(12.0))
        .child(create)
        .children(views)
        .child(search)
        .child(el().grow(1.0))
        .children(Page::NAVIGATION.map(|page| rail_link(s, p, page)))
}

fn home(s: &State, logo: El) -> El {
    let label = s.phrases.texts.calendar.today;
    pressable(el().key("home"), "link", label)
        .child(logo)
        .on_press(|s: &mut State| s.show(s.today()))
}

fn rail_link(s: &State, p: &Palette, page: Page) -> El {
    let label = page.title(s);
    let (fill, ink) = link_colors(s, p, page);
    pressable(el().key(page.key()), "link", label)
        .help(label)
        .size(RAIL_ITEM, RAIL_ITEM)
        .center()
        .radius(18.0)
        .fill(fill)
        .hover_fill(p.hover)
        .child(page_icon(s, p, page, ink))
        .on_press(move |s: &mut State| s.go_to(page))
}

fn sidebar_link(s: &State, p: &Palette, page: Page) -> El {
    let label = page.title(s);
    let (fill, ink) = link_colors(s, p, page);
    pressable(row().key(page.key()), "link", label)
        .w_full()
        .h(theme::FIELD)
        .px(10.0)
        .gap(12.0)
        .items_center()
        .radius(12.0)
        .fill(fill)
        .hover_fill(p.hover)
        .child(page_icon(s, p, page, ink))
        .child(text(label).font(theme::BODY_STRONG).color(ink))
        .on_press(move |s: &mut State| s.go_to(page))
}

fn link_colors(s: &State, p: &Palette, page: Page) -> (Color, Color) {
    if s.pages.last().is_some_and(|open| open.page == page) {
        (p.hover, p.ink)
    } else {
        (p.side, p.soft)
    }
}

fn page_icon(s: &State, p: &Palette, page: Page, ink: Color) -> El {
    let (icon, count) = if page == Page::Inbox {
        (Icon::Inbox, s.data.copy.inbox_count())
    } else {
        (Icon::Person, 0)
    };
    let badge =
        (count > 0).then(|| badge(p, count).pin(Some(BADGE_OFFSET), Some(-6.0), None, None));
    el().child(icon.draw(22.0).color(ink)).children(badge)
}

fn sidebar(scene: &Scene) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let search = s.phrases.texts.search.title;
    let projects = s.data.copy.listed_projects();
    let groups = projects.iter().map(|project| project_group(s, p, project));
    col()
        .w(WIDE)
        .h_full()
        .px(SIDE)
        .py(8.0)
        .gap(24.0)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(home(s, logo(p)))
                .child(
                    round_button(p, SEARCH, Icon::Search, search, p.side).on_press(search::open),
                ),
        )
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
                .children(groups)
                .child(new_project::button(s, p)),
        )
        .child(
            col()
                .w_full()
                .children(Page::NAVIGATION.map(|page| sidebar_link(s, p, page))),
        )
}

fn mini_month(s: &State, p: &Palette) -> El {
    let look = month_grid::Look {
        prefix: "mini",
        size: DAY,
        background: p.side,
        week: (s.view == View::Week).then(|| start_of_week(s.day)),
        marked: None,
    };
    month_grid(s, p, s.day, &look, State::show)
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
    let has_calendars = !project.calendars.is_empty();
    let fold = has_calendars.then(|| {
        pressable(el().key(format!("fold-{id}")), "button", fold_label.clone())
            .help(fold_label)
            .size(FOLD, 32.0)
            .center()
            .child(chevron.draw(14.0).color(p.faint))
            .on_press(move |s: &mut State| s.change_preferences(|device| device.toggle_folded(id)))
    });
    let page = Page::Project(id);
    let title = pressable(row().key(page.key()), "link", name)
        .grow(1.0)
        .w(0.0)
        .h(32.0)
        .pl(if has_calendars { 0.0 } else { FOLD })
        .items_center()
        .child(
            text(name)
                .font(theme::SMALL_BOLD)
                .color(p.ink)
                .truncate()
                .grow(1.0)
                .w(0.0),
        )
        .on_press(move |s: &mut State| s.go_to(page));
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
    let item = Item::Project(id);
    let header = row()
        .w_full()
        .items_center()
        .radius(12.0)
        .hover_group()
        .hover_fill(p.hover)
        .children(fold)
        .child(title)
        .children(has_calendars.then_some(visibility))
        .child(order::handle(s, p, item, name));
    let rows = project
        .calendars
        .iter()
        .filter(|_| !is_folded)
        .map(|calendar| calendar_row(s, p, id, calendar));
    let group = col()
        .key(format!("group-{id}"))
        .w_full()
        .gap(2.0)
        .child(header)
        .children(rows);
    order::target(s, p, item, group.radius(12.0))
}

fn calendar_row(s: &State, p: &Palette, project: ProjectId, calendar: &Calendar) -> El {
    let id = calendar.id;
    let name = calendar.name.as_str();
    let is_shown = s.data.preferences.shows(id);
    let bar = Tones::new(p, calendar).bar;
    let (fill, ink) = if is_shown {
        (bar, p.soft)
    } else {
        (bar.alpha(0.0), p.faint)
    };
    let checkbox = pressable(row().key(format!("calendar-{id}")), "checkbox", name)
        .checked(is_shown)
        .grow(1.0)
        .w(0.0)
        .h(34.0)
        .px(10.0)
        .gap(12.0)
        .items_center()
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
        });
    let item = Item::Calendar(project, id);
    let row = row()
        .key(format!("row-{id}"))
        .w_full()
        .items_center()
        .radius(12.0)
        .hover_group()
        .hover_fill(p.hover)
        .child(checkbox)
        .child(order::handle(s, p, item, name));
    order::target(s, p, item, row)
}
