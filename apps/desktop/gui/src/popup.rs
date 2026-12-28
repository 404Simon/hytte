use std::rc::Rc;

use hytte_client::core::Date;
use jiff::ToSpan;
use rune::{Align, El, ScrollSpec, Side, col, row, text};

use crate::icons::Icon;
use crate::month_grid::{Look, month_grid};
use crate::state::State;
use crate::theme::{self, FIELD_RADIUS, Palette, SMALL_ICON};
use crate::widgets::{pressable, round_button, shadow};

const PADDING: f32 = 8.0;
const DAY: f32 = 36.0;
const MOST_CHOICES: f32 = 320.0;

type PickDay = Rc<dyn Fn(&mut State, Date)>;

pub struct Popup {
    below: String,
    content: Content,
}

enum Content {
    Choices(Vec<Choice>),
    Days {
        shown: Date,
        chosen: Date,
        pick: PickDay,
    },
}

pub struct Choice {
    label: String,
    chosen: bool,
    run: Rc<dyn Fn(&mut State)>,
}

impl Choice {
    pub fn new(label: impl Into<String>, chosen: bool, run: impl Fn(&mut State) + 'static) -> Self {
        Self {
            label: label.into(),
            chosen,
            run: Rc::new(run),
        }
    }
}

impl Popup {
    pub fn choices(below: impl Into<String>, choices: Vec<Choice>) -> Self {
        Self {
            below: below.into(),
            content: Content::Choices(choices),
        }
    }

    pub fn days(
        below: impl Into<String>,
        chosen: Date,
        pick: impl Fn(&mut State, Date) + 'static,
    ) -> Self {
        Self {
            below: below.into(),
            content: Content::Days {
                shown: chosen,
                chosen,
                pick: Rc::new(pick),
            },
        }
    }
}

pub fn view(s: &State, p: &Palette, popup: &Popup) -> El {
    let content = match &popup.content {
        Content::Choices(choices) => list(p, choices),
        Content::Days {
            shown,
            chosen,
            pick,
        } => days(s, p, *shown, *chosen, pick),
    };
    content
        .key("popup")
        .padding(PADDING)
        .radius(FIELD_RADIUS + PADDING / 2.0)
        .fill(p.popup)
        .border(1.0, p.hover)
        .box_shadow(shadow())
        .modal(true, |s: &mut State| s.popup = None)
        .anchored_fit(popup.below.as_str(), Side::Bottom, Align::End, 4.0)
}

fn list(p: &Palette, choices: &[Choice]) -> El {
    let rows = choices.iter().enumerate().map(|(index, choice)| {
        let run = Rc::clone(&choice.run);
        let check = if choice.chosen {
            p.ink
        } else {
            p.ink.alpha(0.0)
        };
        pressable(
            row().key(format!("choice-{index}")),
            "option",
            choice.label.as_str(),
        )
        .a11y_selected(choice.chosen)
        .w_full()
        .h(40.0)
        .px(12.0)
        .gap(16.0)
        .items_center()
        .justify_between()
        .radius(12.0)
        .hover_fill(p.hover)
        .focus_fill(p.hover)
        .child(
            text(choice.label.as_str())
                .font(theme::BODY_STRONG)
                .color(p.ink),
        )
        .child(Icon::Check.draw(SMALL_ICON).color(check))
        .on_press(move |s: &mut State| {
            s.popup = None;
            run(s);
        })
    });
    col().role("listbox").directional_focus().child(
        col()
            .key("choices")
            .min_w(200.0)
            .max_h(MOST_CHOICES)
            .scroll(ScrollSpec::default())
            .children(rows),
    )
}

fn days(s: &State, p: &Palette, shown: Date, chosen: Date, pick: &PickDay) -> El {
    let texts = &s.phrases.texts.calendar;
    let clear = p.popup.alpha(0.0);
    let step = |key, icon, label, direction: i32| {
        round_button(p, key, icon, label, clear).on_press(move |s: &mut State| turn(s, direction))
    };
    let name = format!("{} {}", s.phrases.dates.month(shown), shown.year());
    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .child(step("month-back", Icon::ChevronLeft, texts.back, -1))
        .child(text(name).font(theme::BODY_BOLD).color(p.ink))
        .child(step("month-forward", Icon::ChevronRight, texts.forward, 1));
    let pick = Rc::clone(pick);
    let look = Look {
        prefix: "pick",
        size: DAY,
        background: p.popup,
        week: None,
        marked: Some(chosen),
    };
    let grid = month_grid(s, p, shown, &look, move |s, day| {
        s.popup = None;
        pick(s, day);
    });
    col().child(header).child(grid)
}

fn turn(s: &mut State, months: i32) {
    if let Some(Popup {
        content: Content::Days { shown, .. },
        ..
    }) = &mut s.popup
        && let Ok(next) = shown.first_of_month().checked_add(months.months())
    {
        *shown = next;
    }
}
