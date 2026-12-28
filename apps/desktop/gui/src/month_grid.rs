use std::rc::Rc;

use hytte_client::core::Date;
use hytte_texts::week_of;
use rune::{Color, El, col, el, row, text};

use crate::days::{WEEK, days, is_same_month, weeks_of_month};
use crate::state::State;
use crate::theme::{self, Palette};
use crate::widgets::pressable;

pub struct Look {
    pub prefix: &'static str,
    pub size: f32,
    pub background: Color,
    pub week: Option<Date>,
    pub marked: Option<Date>,
}

pub fn month_grid(
    s: &State,
    p: &Palette,
    month: Date,
    look: &Look,
    pick: impl Fn(&mut State, Date) + 'static,
) -> El {
    let Look {
        prefix,
        size,
        background,
        week,
        marked,
    } = *look;
    let pick = Rc::new(pick);
    let letters = week_of(s.today()).map(|day| {
        let name = s.phrases.dates.short_weekday(day);
        let letter: String = name.chars().take(1).collect();
        el().size(size, 24.0)
            .center()
            .child(text(letter).font(theme::TINY_STRONG).color(p.faint))
    });
    let weeks = weeks_of_month(month).into_iter().map(|first| {
        let in_shown_week = week == Some(first);
        let fill = if in_shown_week {
            p.ink.alpha(0.15)
        } else {
            background
        };
        let days = days(first, WEEK).map(|day| {
            let (fill, hover, ink) = if day == s.today() {
                (p.accent, p.accent, p.on_accent)
            } else if marked == Some(day) {
                (p.ink, p.ink, p.panel)
            } else if in_shown_week {
                (p.hover.alpha(0.0), p.hover, p.ink)
            } else if is_same_month(day, month) {
                (p.hover.alpha(0.0), p.hover, p.soft)
            } else {
                (p.hover.alpha(0.0), p.hover, p.faint)
            };
            let pick = Rc::clone(&pick);
            let label = s.phrases.dates.long_day(day);
            pressable(el().key(format!("{prefix}-{day}")), "button", label)
                .size(size, size)
                .center()
                .radius(size / 2.0)
                .fill(fill)
                .hover_fill(hover)
                .child(
                    text(day.day().to_string())
                        .font(theme::tabular(theme::TINY_STRONG))
                        .color(ink),
                )
                .on_press(move |s: &mut State| pick(s, day))
        });
        row()
            .key(format!("{prefix}-week-{first}"))
            .radius(size / 2.0)
            .fill(fill)
            .children(days)
    });
    col().child(row().children(letters)).children(weeks)
}
