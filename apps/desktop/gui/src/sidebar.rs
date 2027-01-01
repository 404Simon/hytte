use std::sync::Arc;

use hytte_client::types::{Calendar, ProjectId};
use hytte_client::{Panel, Project};
use hytte_texts::{fill, start_of_week};
use rune::{Color, El, ScrollSpec, col, el, row, text};

use crate::icons::Icon;
use crate::logo::logo;
use crate::month_grid::{self, month_grid};
use crate::order::{self, Item};
use crate::pages::Page;
use crate::panels::{SIDEBAR, SLIDE};
use crate::shell::Scene;
use crate::state::{State, View};
use crate::theme::{self, CONTROL, Palette, Tones};
use crate::widgets::{badge, pressable, round_button};
use crate::{new_project, search};

const SIDE: f32 = 18.0;
const INNER: f32 = SIDEBAR - SIDE * 2.0;
const SEARCH: &str = "search";
const FOLD: f32 = 32.0;
const BADGE_OFFSET: f32 = 12.0;
const DAY: f32 = INNER / 7.0;

pub fn view(scene: &Scene, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        layout,
        ..
    } = scene;
    let is_open = layout.has_sidebar;
    let label = s.phrases.texts.sidebar.title;
    let toggle = round_button(p, "toggle-sidebar", Icon::PanelLeft, label, p.side)
        .help_keys(["S"])
        .expanded(is_open)
        .on_press(|s: &mut State| s.toggle_panel(Panel::Sidebar));
    let search = s.phrases.texts.search.title;
    let search = link(p, SEARCH, search, is_open)
        .fill(p.side)
        .child(Icon::Search.draw(22.0).color(p.soft))
        .children(is_open.then(|| link_text(search, p.soft)))
        .on_press(search::open);
    let content = is_open.then(|| {
        col()
            .key("sidebar-content")
            .w(INNER)
            .grow(1.0)
            .min_h(0.0)
            .gap(20.0)
            .child(mini_month(s, p))
            .child(projects(s, p))
    });
    col()
        .key("sidebar")
        .h(height)
        .animated_width(layout.navigation(), SLIDE)
        .clip_x()
        .fill(p.side)
        .px(SIDE)
        .py(16.0)
        .gap(20.0)
        .child(
            col()
                .w_full()
                .gap(12.0)
                .child(
                    row()
                        .h(CONTROL)
                        .gap(10.0)
                        .items_center()
                        .child(toggle)
                        .children(is_open.then(|| home(s, logo(p)))),
                )
                .child(search),
        )
        .child(content.unwrap_or_else(|| el().grow(1.0)))
        .child(
            col()
                .w_full()
                .children(Page::NAVIGATION.map(|page| page_link(s, p, page, is_open))),
        )
}

fn home(s: &State, logo: El) -> El {
    let label = s.phrases.texts.calendar.today;
    pressable(el().key("home"), "link", label)
        .child(logo)
        .on_press(|s: &mut State| s.show(s.today()))
}

fn link(p: &Palette, key: &str, label: &str, is_open: bool) -> El {
    let link = pressable(row().key(key), "link", label)
        .w_full()
        .h(theme::FIELD)
        .px(9.0)
        .gap(12.0)
        .items_center()
        .radius(12.0)
        .hover_fill(p.hover);
    if is_open { link } else { link.help(label) }
}

fn link_text(label: &str, ink: Color) -> El {
    text(label).font(theme::BODY_STRONG).color(ink)
}

fn page_link(s: &State, p: &Palette, page: Page, is_open: bool) -> El {
    let label = page.title(s);
    let (fill, ink) = link_colors(s, p, page);
    link(p, page.key().as_ref(), label, is_open)
        .fill(fill)
        .child(page_icon(s, p, page, ink))
        .children(is_open.then(|| link_text(label, ink)))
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

fn projects(s: &State, p: &Palette) -> El {
    let projects = s.data.copy.listed_projects();
    let groups = projects.iter().map(|project| project_group(s, p, project));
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
        .child(new_project::button(s, p))
}

fn mini_month(s: &State, p: &Palette) -> El {
    let look = month_grid::Look {
        prefix: "mini",
        size: DAY,
        background: p.side,
        week: (s.view == View::Week).then(|| start_of_week(s.day)),
        marked: Some(s.day),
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
