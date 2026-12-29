use std::rc::Rc;

use hytte_client::core::Date;
use hytte_client::types::Calendar;
use rune::{
    Align, Color, Cursor, El, Shadow, TextEdit, Transition, auto_grow, col, el, row, text,
    text_input,
};

use crate::icons::Icon;
use crate::state::State;
use crate::theme::{
    self, CONTROL, DIALOG_RADIUS, FIELD_RADIUS, ICON, LARGE_CONTROL, Palette, SMALL_ICON, Tones,
    poster,
};

pub const DIALOG_WIDTH: f32 = 448.0;
pub const DIALOG_PADDING: f32 = 28.0;

#[derive(Clone, Copy)]
pub enum Look {
    Primary,
    Quiet,
    Danger,
}

pub fn pressable(element: El, role: &'static str, label: impl Into<String>) -> El {
    element
        .role(role)
        .label(label)
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
}

pub fn button(p: &Palette, key: &str, label: &str, look: Look) -> El {
    let (fill, hover, ink) = match look {
        Look::Primary => (p.accent, p.accent.mix(Color::WHITE, 0.08), p.on_accent),
        Look::Quiet => (p.hover, p.lifted, p.ink),
        Look::Danger => (p.hover, p.lifted, p.danger),
    };
    pressable(el().key(key), "button", label)
        .h(LARGE_CONTROL)
        .px(20.0)
        .center()
        .radius(LARGE_CONTROL / 2.0)
        .fill(fill)
        .hover_fill(hover)
        .press_scale(0.97)
        .child(text(label).font(theme::BODY_BOLD).color(ink))
}

pub fn small_button(p: &Palette, key: &str, label: &str) -> El {
    button(p, key, label, Look::Quiet)
        .h(theme::FIELD)
        .px(16.0)
        .radius(theme::FIELD / 2.0)
}

pub fn text_link(p: &Palette, key: &str, label: &str) -> El {
    pressable(col().key(key), "link", label)
        .min_h(28.0)
        .justify_center()
        .child(
            text(label)
                .font(theme::SMALL_STRONG)
                .color(p.accent_text)
                .wrap(),
        )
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

pub fn secret(
    p: &Palette,
    edit: &TextEdit,
    input: El,
    key: &str,
    label: &str,
    lens: impl for<'a> Fn(&'a mut State) -> Option<&'a mut TextEdit> + 'static,
) -> El {
    let is_revealed = edit.is_revealed();
    let icon = if is_revealed { Icon::EyeOff } else { Icon::Eye };
    let inset = (LARGE_CONTROL - CONTROL) / 2.0;
    let reveal = round_button(p, &format!("reveal-{key}"), icon, label, Color::TRANSPARENT)
        .role("switch")
        .checked(is_revealed)
        .pin(None, Some(inset), Some(inset), None)
        .on_press(move |s: &mut State| {
            if let Some(edit) = lens(s) {
                edit.set_revealed(!is_revealed);
            }
        });
    el().w_full()
        .child(input.pr(LARGE_CONTROL).secure())
        .child(reveal)
}

pub fn notes(
    p: &Palette,
    edit: &TextEdit,
    key: &str,
    label: &str,
    lens: impl for<'a> Fn(&'a mut State) -> Option<&'a mut TextEdit> + 'static,
) -> El {
    let input = text_input(edit, theme::BODY)
        .key(key)
        .label(label)
        .color(p.ink)
        .caret(p.ink, p.accent.alpha(0.35))
        .w_full()
        .px(16.0)
        .py(12.0)
        .on_edit_opt(lens);
    auto_grow(input, 3, 8)
        .w_full()
        .radius(FIELD_RADIUS)
        .fill(p.hover)
}

pub fn select(p: &Palette, key: &str, label: &str, shown: &str) -> El {
    pressable(row().key(key), "combobox", label)
        .h(theme::FIELD)
        .pl(16.0)
        .pr(14.0)
        .gap(8.0)
        .items_center()
        .radius(theme::FIELD / 2.0)
        .fill(p.hover)
        .hover_fill(p.lifted)
        .child(text(shown).font(theme::BODY_STRONG).color(p.ink))
        .child(Icon::ChevronDown.draw(SMALL_ICON).color(p.soft))
}

pub fn calendar_chip(
    p: &Palette,
    key: &str,
    role: &'static str,
    calendar: &Calendar,
    is_chosen: bool,
) -> El {
    let tones = Tones::new(p, calendar);
    let name = calendar.name.as_str();
    let (fill, hover, ink) = if is_chosen {
        (tones.slab, tones.slab, tones.ink)
    } else {
        (p.hover, p.lifted, p.ink)
    };
    pressable(row().key(key), role, name)
        .checked(is_chosen)
        .h(CONTROL)
        .max_w_frac(1.0)
        .px(16.0)
        .gap(8.0)
        .items_center()
        .radius(CONTROL / 2.0)
        .fill(fill)
        .hover_fill(hover)
        .child(el().size(12.0, 12.0).radius(4.0).fill(tones.bar))
        .child(text(name).font(theme::BODY_STRONG).color(ink).truncate())
}

pub fn badge(p: &Palette, count: usize) -> El {
    const SIZE: f32 = 18.0;
    el().min_w(SIZE)
        .h(SIZE)
        .px(4.0)
        .center()
        .radius(SIZE / 2.0)
        .fill(p.accent)
        .child(
            text(count.to_string())
                .font(theme::TINY_STRONG)
                .color(p.on_accent),
        )
}

pub fn toggle(p: &Palette, key: &str, label: &str, is_on: bool) -> El {
    let (track, left) = if is_on {
        (p.accent, 24.0)
    } else {
        (p.hover, 4.0)
    };
    let knob = el()
        .absolute(left, 4.0)
        .size(20.0, 20.0)
        .radius(10.0)
        .fill(p.panel);
    pressable(row().key(key), "switch", label)
        .checked(is_on)
        .w_full()
        .h(theme::FIELD)
        .gap(12.0)
        .items_center()
        .justify_between()
        .child(text(label).font(theme::BODY_STRONG).color(p.ink))
        .child(el().size(48.0, 28.0).radius(14.0).fill(track).child(knob))
}

pub fn sidebar_toggle(p: &Palette, label: &str, is_shown: bool) -> El {
    toggle(p, "sidebar-shown", label, is_shown)
}

pub fn choice(
    p: &Palette,
    key: &str,
    label: &str,
    options: &[(&str, bool)],
    choose: impl Fn(&mut State, usize) + 'static,
) -> El {
    let choose = Rc::new(choose);
    let options = options.iter().enumerate().map(|(index, (option, chosen))| {
        let (fill, hover, ink) = if *chosen {
            (p.panel, p.panel, p.ink)
        } else {
            (p.hover, p.lifted, p.soft)
        };
        let choose = Rc::clone(&choose);
        pressable(el().key(format!("{key}-{index}")), "radio", *option)
            .checked(*chosen)
            .h(CONTROL)
            .grow(1.0)
            .center()
            .radius(CONTROL / 2.0)
            .fill(fill)
            .hover_fill(hover)
            .child(text(*option).font(theme::BODY_BOLD).color(ink))
            .on_press(move |s: &mut State| choose(s, index))
    });
    row()
        .role("radiogroup")
        .label(label)
        .w_full()
        .padding(4.0)
        .radius(CONTROL / 2.0 + 4.0)
        .fill(p.hover)
        .children(options)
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
    (width, height): (f32, f32),
    close: impl Fn(&mut State) + 'static,
    content: El,
) -> El {
    let body = col()
        .key("dialog-body")
        .w_full()
        .max_h(height * 0.85)
        .padding(DIALOG_PADDING)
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
            .w(width)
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
