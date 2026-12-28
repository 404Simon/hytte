use std::collections::HashMap;

use hytte_client::core::{Date, Zone};
use hytte_client::types::{Answer, CalendarId, Member, ProjectId};
use hytte_client::{AnswerFilter, Filters, Found, Occurrence, Query, Repetition, Search};
use hytte_texts::fill;
use jiff::civil::DateTime;
use rune::{El, ScrollSpec, TextEdit, Tx, col, row, text, text_input};

use crate::calendar;
use crate::icons::Icon;
use crate::popup::{Choice, Popup};
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme::{self, DIALOG_RADIUS, FIELD_RADIUS, ICON, LARGE_CONTROL, Palette};
use crate::widgets::{
    Look, backdrop, badge, button, calendar_chip, labelled, pressable, round_button, select, shadow,
};

const WIDTH: f32 = 672.0;
const PADDING: f32 = 16.0;
const TOP: f32 = 0.08;
const TALLEST: f32 = 0.8;
const STEP: usize = 30;
const FIELD: &str = "search-field";

pub struct SearchPanel {
    text: TextEdit,
    filters: Filters,
    is_filtering: bool,
    limit: usize,
    index: Search,
    searched: String,
    found: Option<Found>,
}

pub struct Context<'a> {
    pub own_email: &'a str,
    pub members: &'a HashMap<ProjectId, Vec<Member>>,
    pub now: DateTime,
    pub zone: &'a Zone,
}

impl SearchPanel {
    pub fn index(&mut self, index: Search) {
        self.index = index;
    }

    pub fn has_new_text(&self) -> bool {
        self.text.text != self.searched
    }

    pub fn search(&mut self, context: &Context<'_>) {
        self.searched.clone_from(&self.text.text);
        let is_idle = self.searched.trim().is_empty() && self.filters.count() == 0;
        self.found = (!is_idle).then(|| {
            self.index.find(&Query {
                text: &self.searched,
                filters: &self.filters,
                own_email: context.own_email,
                members: context.members,
                now: context.now,
                zone: context.zone,
            })
        });
    }

    fn first(&self) -> Option<&Occurrence> {
        let Found { upcoming, past } = self.found.as_ref()?;
        upcoming.first().or_else(|| past.first())
    }
}

pub fn open(s: &mut State, tx: &mut Tx) {
    for project in &s.data.copy.projects {
        if !project.is_personal() {
            s.load_members(project.id());
        }
    }
    s.dialog = Some(Dialog::Search(Box::new(SearchPanel {
        text: TextEdit::default(),
        filters: Filters::default(),
        is_filtering: false,
        limit: STEP,
        index: s.search_index(),
        searched: String::new(),
        found: None,
    })));
    tx.focus_when_shown(FIELD, false);
}

pub fn focus_first(s: &State, tx: &mut Tx) -> bool {
    let Some(Dialog::Search(panel)) = &s.dialog else {
        return false;
    };
    let Some(first) = panel.first().filter(|_| tx.text_focused()) else {
        return false;
    };
    tx.focus(calendar::tile_key(first), true);
    true
}

fn current(s: &mut State) -> Option<&mut SearchPanel> {
    match &mut s.dialog {
        Some(Dialog::Search(panel)) => Some(panel),
        _ => None,
    }
}

fn filter(s: &mut State, change: impl FnOnce(&mut Filters)) {
    if let Some(panel) = current(s) {
        change(&mut panel.filters);
        panel.limit = STEP;
    }
    s.search_again();
}

fn open_first(s: &mut State, _: &mut Tx) {
    s.search_again();
    if let Some(id) = current(s).and_then(|panel| Some(panel.first()?.id())) {
        s.show_event(id);
    }
}

pub fn view(scene: &Scene, panel: &SearchPanel, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let title = s.phrases.texts.search.title;
    let filters = panel.is_filtering.then(|| filter_panel(s, p, panel));
    let clear = (panel.filters.count() > 0).then(|| {
        button(
            p,
            "clear-filters",
            s.phrases.texts.search.clear,
            Look::Quiet,
        )
        .on_press(|s: &mut State| filter(s, |filters| *filters = Filters::default()))
    });
    let body = col()
        .key("search-body")
        .w_full()
        .max_h(height * TALLEST - LARGE_CONTROL - PADDING * 2.0)
        .px(PADDING)
        .pb(PADDING)
        .gap(PADDING)
        .items_start()
        .scroll(ScrollSpec::default())
        .children(filters)
        .children(clear)
        .child(results(scene, panel));
    backdrop(p)
        .key("dialog")
        .justify_center()
        .items_start()
        .pt(height * TOP)
        .child(
            col()
                .role("dialog")
                .label(title)
                .w(WIDTH)
                .max_w_frac(0.94)
                .radius(DIALOG_RADIUS)
                .fill(p.popup)
                .box_shadow(shadow())
                .modal(true, |s: &mut State| s.dialog = None)
                .child(header(s, p, panel))
                .child(body),
        )
}

fn header(s: &State, p: &Palette, panel: &SearchPanel) -> El {
    let texts = s.phrases.texts;
    let clear = p.popup.alpha(0.0);
    let input = text_input(&panel.text, theme::BODY)
        .key(FIELD)
        .label(texts.search.field)
        .placeholder(texts.search.field, p.faint)
        .color(p.ink)
        .caret(p.ink, p.accent.alpha(0.35))
        .single_line()
        .grow(1.0)
        .w(0.0)
        .on_edit_opt(|s| Some(&mut current(s)?.text))
        .on_submit(open_first);
    let field = row()
        .grow(1.0)
        .w(0.0)
        .h(LARGE_CONTROL)
        .px(PADDING)
        .gap(12.0)
        .items_center()
        .radius(LARGE_CONTROL / 2.0)
        .fill(p.hover)
        .child(Icon::Search.draw(ICON).color(p.soft))
        .child(input);
    let count = panel.filters.count();
    let filters = round_button(p, "filters", Icon::Filter, texts.search.filters, clear)
        .expanded(panel.is_filtering)
        .children((count > 0).then(|| badge(p, count).pin(None, Some(-2.0), Some(-2.0), None)))
        .on_press(|s: &mut State| {
            if let Some(panel) = current(s) {
                panel.is_filtering = !panel.is_filtering;
            }
        });
    let close = round_button(p, "close-search", Icon::Close, texts.common.close, clear)
        .on_press(|s: &mut State| s.dialog = None);
    row()
        .w_full()
        .padding(PADDING)
        .gap(8.0)
        .items_center()
        .child(field)
        .child(filters)
        .child(close)
}

fn results(scene: &Scene, panel: &SearchPanel) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = &s.phrases.texts.search;
    let Some(Found { upcoming, past }) = &panel.found else {
        return calendar::nothing(p, texts.hint);
    };
    let count = upcoming.len() + past.len();
    if count == 0 {
        return calendar::nothing(p, texts.nothing);
    }
    let list = |title, found: &[Occurrence], limit| {
        (!found.is_empty() && limit > 0).then(|| {
            let tiles = found.iter().take(limit);
            col()
                .key(title)
                .w_full()
                .gap(8.0)
                .child(text(title).font(theme::SMALL_BOLD).color(p.soft))
                .children(tiles.map(|occurrence| calendar::dated_tile(scene, occurrence)))
        })
    };
    let more = (count > panel.limit).then(|| {
        button(p, "more-results", texts.more, Look::Quiet)
            .w_full()
            .on_press(|s: &mut State| {
                if let Some(panel) = current(s) {
                    panel.limit += STEP;
                }
            })
    });
    let past_limit = panel.limit.saturating_sub(upcoming.len());
    col()
        .role("status")
        .label(fill(texts.count, &[("count", &count.to_string())]))
        .w_full()
        .gap(24.0)
        .directional_focus()
        .children(list(texts.upcoming, upcoming, panel.limit))
        .children(list(texts.past, past, past_limit))
        .children(more)
}

fn filter_panel(s: &State, p: &Palette, panel: &SearchPanel) -> El {
    let texts = &s.phrases.texts.search;
    let Filters { from, to, .. } = &panel.filters;
    let days = row()
        .gap(PADDING)
        .flex_wrap()
        .child(day_filter(
            s,
            p,
            "from",
            texts.from,
            *from,
            |filters, day| {
                filters.from = Some(day);
                filters.to = filters.to.filter(|to| *to >= day);
            },
        ))
        .child(day_filter(s, p, "to", texts.to, *to, |filters, day| {
            filters.to = Some(day);
            filters.from = filters.from.filter(|from| *from <= day);
        }))
        .child(person_filter(s, p, panel))
        .child(answer_filter(s, p, panel))
        .child(repetition_filter(s, p, panel));
    col()
        .key("filter-panel")
        .w_full()
        .gap(PADDING)
        .padding(PADDING)
        .radius(FIELD_RADIUS + 8.0)
        .fill(p.raised)
        .child(calendar_filter(s, p, panel))
        .child(days)
}

fn calendar_filter(s: &State, p: &Palette, panel: &SearchPanel) -> El {
    let label = s.phrases.texts.search.calendars;
    let chosen = &panel.filters.calendars;
    let projects = s.data.copy.sorted_projects();
    let projects = projects
        .iter()
        .filter(|project| !project.calendars.is_empty())
        .map(|project| {
            let calendars: Vec<CalendarId> = project
                .calendars
                .iter()
                .map(|calendar| calendar.id)
                .collect();
            let is_complete = calendars.iter().all(|id| chosen.contains(id));
            let name = s.phrases.project_name(project);
            let title = pressable(
                row().key(format!("filter-{}", project.id())),
                "checkbox",
                name,
            )
            .checked(is_complete)
            .min_h(28.0)
            .items_center()
            .child(text(name).font(theme::SMALL_BOLD).color(p.ink))
            .on_press(move |s: &mut State| choose_calendars(s, &calendars, !is_complete));
            let chips = project.calendars.iter().map(|calendar| {
                let id = calendar.id;
                let is_chosen = chosen.contains(&id);
                calendar_chip(p, &format!("only-{id}"), "checkbox", calendar, is_chosen)
                    .on_press(move |s: &mut State| choose_calendars(s, &[id], !is_chosen))
            });
            col()
                .w_full()
                .gap(4.0)
                .child(title)
                .child(row().w_full().gap(8.0).flex_wrap().children(chips))
        });
    let projects = col()
        .role("group")
        .label(label)
        .w_full()
        .gap(12.0)
        .children(projects);
    labelled(p, label, projects)
}

fn choose_calendars(s: &mut State, calendars: &[CalendarId], chosen: bool) {
    filter(s, |filters| {
        for id in calendars {
            if chosen {
                filters.calendars.insert(*id);
            } else {
                filters.calendars.remove(id);
            }
        }
    });
}

fn filter_select(p: &Palette, key: &str, label: &str, shown: &str) -> El {
    select(p, key, &format!("{label}: {shown}"), shown).fill(p.hover)
}

fn day_filter(
    s: &State,
    p: &Palette,
    key: &'static str,
    label: &str,
    day: Option<Date>,
    choose: fn(&mut Filters, Date),
) -> El {
    let shown = day.map_or_else(|| "–".to_owned(), |day| s.phrases.dates.long_date(day));
    let shown_day = day.unwrap_or_else(|| s.today());
    let select = filter_select(p, key, label, &shown).on_press(move |s: &mut State| {
        s.popup = Some(Popup::days(key, shown_day, move |s, day| {
            filter(s, |filters| choose(filters, day));
        }));
    });
    col()
        .gap(6.0)
        .child(text(label).font(theme::SMALL_STRONG).color(p.soft))
        .child(select)
}

fn choice_filter<T: PartialEq + Clone + 'static>(
    p: &Palette,
    key: &'static str,
    label: &str,
    options: Vec<(T, String)>,
    chosen: &T,
    choose: fn(&mut Filters, T),
) -> El {
    let shown = options.iter().find(|(value, _)| value == chosen);
    let shown = shown.map_or("", |(_, name)| name.as_str());
    let select = filter_select(p, key, label, shown);
    let chosen = chosen.clone();
    let select = select.on_press(move |s: &mut State| {
        let choices = options.iter().map(|(value, name)| {
            let picked = value.clone();
            Choice::new(name.as_str(), *value == chosen, move |s| {
                filter(s, |filters| choose(filters, picked.clone()));
            })
        });
        s.popup = Some(Popup::choices(key, choices.collect()));
    });
    col()
        .gap(6.0)
        .child(text(label).font(theme::SMALL_STRONG).color(p.soft))
        .child(select)
}

fn person_filter(s: &State, p: &Palette, panel: &SearchPanel) -> El {
    let texts = &s.phrases.texts.search;
    let guests = s.data.copy.known_guests();
    let guests = guests
        .iter()
        .map(|email| (email.to_string(), email.to_string()));
    let members = s.members.values().flatten();
    let members = members.map(|member| {
        let name = format!("{} ({})", *member.name, *member.email);
        (member.email.to_string(), name)
    });
    let people: HashMap<String, String> = guests.chain(members).collect();
    let mut people: Vec<_> = people
        .into_iter()
        .map(|(email, name)| (Some(email), name))
        .collect();
    people.sort_by_cached_key(|(_, name)| name.to_lowercase());
    people.insert(0, (None, texts.anyone.to_owned()));
    let chosen = &panel.filters.email;
    choice_filter(
        p,
        "person",
        texts.person,
        people,
        chosen,
        |filters, email| {
            filters.email = email;
        },
    )
}

fn answer_filter(s: &State, p: &Palette, panel: &SearchPanel) -> El {
    let texts = &s.phrases.texts.search;
    let answered = &s.phrases.texts.event.answered;
    let answers = [
        (AnswerFilter::Any, texts.any_answer),
        (AnswerFilter::Is(Some(Answer::Yes)), answered.yes),
        (AnswerFilter::Is(Some(Answer::Maybe)), answered.maybe),
        (AnswerFilter::Is(Some(Answer::No)), answered.no),
        (AnswerFilter::Is(None), answered.none),
    ];
    let answers = answers.map(|(answer, name)| (answer, name.to_owned()));
    let chosen = &panel.filters.answer;
    choice_filter(
        p,
        "answer",
        texts.answer,
        answers.into(),
        chosen,
        |filters, answer| filters.answer = answer,
    )
}

fn repetition_filter(s: &State, p: &Palette, panel: &SearchPanel) -> El {
    let texts = &s.phrases.texts.search;
    let repetitions = [
        (Repetition::Any, texts.repetitions.any),
        (Repetition::Repeating, texts.repetitions.repeating),
        (Repetition::Single, texts.repetitions.single),
    ];
    let repetitions = repetitions.map(|(repetition, name)| (repetition, name.to_owned()));
    let chosen = &panel.filters.repetition;
    choice_filter(
        p,
        "repetition",
        texts.repetition,
        repetitions.into(),
        chosen,
        |filters, repetition| filters.repetition = repetition,
    )
}
