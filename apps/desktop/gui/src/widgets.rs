use hytte_client::core::Date;
use rune::{
    Align, Color, Cursor, El, Shadow, TextEdit, Transition, col, el, row, text, text_input,
};

use crate::icons::Icon;
use crate::state::State;
use crate::theme::{
    self, CONTROL, DIALOG_RADIUS, FIELD_RADIUS, ICON, LARGE_CONTROL, Palette, poster,
};

const DIALOG_WIDTH: f32 = 448.0;

pub fn pressable(element: El, role: &'static str, label: impl Into<String>) -> El {
    element
        .role(role)
        .label(label)
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
}

pub fn button(p: &Palette, key: &str, label: &str) -> El {
    pressable(el().key(key), "button", label)
        .h(LARGE_CONTROL)
        .px(20.0)
        .center()
        .radius(LARGE_CONTROL / 2.0)
        .fill(p.accent)
        .hover_fill(p.accent.mix(Color::WHITE, 0.08))
        .press_scale(0.97)
        .child(text(label).font(theme::BODY_BOLD).color(p.on_accent))
}

pub fn enabled(element: El, on: bool) -> El {
    if on {
        element
    } else {
        element.disabled(true).opacity(0.6)
    }
}

pub fn round_button(p: &Palette, key: &str, icon: Icon, label: &str, fill: Color) -> El {
    pressable(el().key(key), "button", label)
        .help(label)
        .size(CONTROL, CONTROL)
        .center()
        .radius(CONTROL / 2.0)
        .fill(fill)
        .hover_fill(p.ink.alpha(0.12))
        .child(icon.draw(ICON).color(p.ink))
}

pub fn field(p: &Palette, edit: &TextEdit, key: &str, label: &str) -> El {
    text_input(edit, theme::BODY)
        .key(key)
        .label(label)
        .color(p.ink)
        .caret(p.ink, p.accent.alpha(0.35))
        .single_line()
        .h(LARGE_CONTROL)
        .w_full()
        .px(16.0)
        .align_y(Align::Center)
        .radius(FIELD_RADIUS)
        .fill(p.hover)
        .focus_border(p.accent)
}

pub fn labelled(p: &Palette, label: &str, input: El) -> El {
    col()
        .w_full()
        .gap(6.0)
        .child(text(label).font(theme::SMALL_STRONG).color(p.soft))
        .child(input)
}

pub fn error_text(p: &Palette, message: &str) -> El {
    text(message)
        .role("alert")
        .font(theme::BODY_STRONG)
        .color(p.danger)
        .wrap()
}

pub fn shadow() -> Shadow {
    Shadow {
        x: 0.0,
        y: 25.0,
        blur: 50.0,
        spread: -12.0,
        color: Color::BLACK.alpha(0.4),
        inset: false,
    }
}

pub fn backdrop(p: &Palette) -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(p.scrim)
        .transition(Transition::opacity())
}

pub fn dialog(
    p: &Palette,
    title: &str,
    height: f32,
    close: impl Fn(&mut State) + 'static,
    content: El,
) -> El {
    let body = col()
        .key("dialog-body")
        .w_full()
        .max_h(height * 0.85)
        .padding(28.0)
        .scroll(rune::ScrollSpec::default())
        .child(
            text(title)
                .role("heading")
                .font(poster(48.0))
                .color(p.ink)
                .wrap()
                .pb(24.0),
        )
        .child(content);
    backdrop(p).key("dialog").center().child(
        el().role("dialog")
            .label(title)
            .w(DIALOG_WIDTH)
            .max_w_frac(0.94)
            .radius(DIALOG_RADIUS)
            .fill(p.popup)
            .box_shadow(shadow())
            .modal(true, close)
            .child(body),
    )
}

pub fn day_number(p: &Palette, day: Date, today: Date, ink: Color) -> El {
    const SIZE: f32 = 34.0;
    let (fill, ink) = if day == today {
        (p.accent, p.on_accent)
    } else {
        (Color::TRANSPARENT, ink)
    };
    el().size(SIZE, SIZE)
        .center()
        .radius(SIZE / 2.0)
        .fill(fill)
        .child(
            text(day.day().to_string())
                .font(theme::tabular(poster(27.0)))
                .color(ink),
        )
}

pub fn icon_row(p: &Palette, icon: Icon, content: El) -> El {
    row()
        .w_full()
        .gap(14.0)
        .child(icon.draw(ICON).color(p.soft).mt(2.0))
        .child(content.grow(1.0).w(0.0))
}
