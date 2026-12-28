use rune::{Color, El, Tx, el, row, text};

use crate::editor::start_creating;
use crate::icons::Icon;
use crate::landscape::landscape;
use crate::shell::Scene;
use crate::state::{State, View};
use crate::theme::{self, CONTROL, ICON, Palette, poster};
use crate::widgets::{pressable, round_button};

const TALL: f32 = 184.0;
const SHORT: f32 = 152.0;
const SHORT_BELOW: f32 = 784.0;
const TAB: f32 = 34.0;

pub fn height(height: f32) -> f32 {
    if height < SHORT_BELOW { SHORT } else { TALL }
}

pub fn view(scene: &Scene, width: f32, height: f32, is_wide: bool) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let (title, detail) = title(s);
    let (size, bottom) = if height < TALL {
        (72.0, 26.0)
    } else {
        (84.0, 30.0)
    };
    let create = is_wide.then(|| create_button(s, p));
    el().size(width, height)
        .child(landscape(p, s.day, width, height))
        .child(
            row()
                .pin(Some(16.0), Some(14.0), Some(16.0), None)
                .justify_between()
                .child(steps(s, p))
                .child(row().gap(8.0).child(tabs(s, p)).children(create)),
        )
        .child(
            row()
                .pin(Some(28.0), None, None, Some(bottom))
                .gap(size * 0.2)
                .child(text(title).role("heading").font(poster(size)).color(p.ink))
                .child(text(detail).font(poster(size)).color(p.ink.alpha(0.6))),
        )
}

fn create_button(s: &State, p: &Palette) -> El {
    let label = s.phrases.texts.editor.create;
    pressable(row().key("create"), "button", label)
        .h(CONTROL)
        .pl(12.0)
        .pr(18.0)
        .gap(6.0)
        .items_center()
        .radius(CONTROL / 2.0)
        .fill(p.accent)
        .hover_fill(p.accent.mix(Color::WHITE, 0.08))
        .press_scale(0.95)
        .child(Icon::Plus.draw(ICON).color(p.on_accent))
        .child(text(label).font(theme::SMALL_BOLD).color(p.on_accent))
        .on_press(|s: &mut State, tx: &mut Tx| start_creating(s, s.day, None, tx))
}

fn title(s: &State) -> (String, String) {
    let month = s.phrases.dates.month(s.day);
    if s.view == View::Week {
        let week = s.day.iso_week_date().week().to_string();
        let texts = &s.phrases.texts.calendar;
        let title = hytte_texts::fill(texts.week_number, &[("number", &week)]);
        (title, month)
    } else {
        (month, s.day.year().to_string())
    }
}

fn pill(p: &Palette) -> El {
    row()
        .h(CONTROL)
        .items_center()
        .radius(CONTROL / 2.0)
        .fill(p.panel.alpha(0.8))
}

fn steps(s: &State, p: &Palette) -> El {
    let texts = &s.phrases.texts.calendar;
    let clear = p.panel.alpha(0.0);
    let today = pressable(el().key("today"), "button", texts.today)
        .h(CONTROL)
        .px(12.0)
        .center()
        .radius(CONTROL / 2.0)
        .hover_fill(p.ink.alpha(0.12))
        .child(text(texts.today).font(theme::SMALL_BOLD).color(p.ink))
        .on_press(|s: &mut State| s.show(s.today()));
    pill(p)
        .child(
            round_button(p, "back", Icon::ChevronLeft, texts.back, clear)
                .on_press(|s: &mut State| s.step(-1)),
        )
        .child(today)
        .child(
            round_button(p, "forward", Icon::ChevronRight, texts.forward, clear)
                .on_press(|s: &mut State| s.step(1)),
        )
}

fn tabs(s: &State, p: &Palette) -> El {
    pill(p).px(3.0).children(View::ALL.map(|view| {
        let label = view.label(s.phrases.texts);
        let (fill, hover, ink) = if s.view == view {
            (p.ink, p.ink, p.panel)
        } else {
            (p.ink.alpha(0.0), p.ink.alpha(0.12), p.soft)
        };
        pressable(el().key(format!("view-{label}")), "tab", label)
            .a11y_selected(s.view == view)
            .h(TAB)
            .px(16.0)
            .center()
            .radius(TAB / 2.0)
            .fill(fill)
            .hover_fill(hover)
            .child(text(label).font(theme::SMALL_BOLD).color(ink))
            .on_press(move |s: &mut State| s.switch_to(view))
    }))
}
