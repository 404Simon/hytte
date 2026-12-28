use hytte_client::types::Color;
use hytte_client::{offered_colors, usual_color};
use rune::{El, el, row};

use crate::state::State;
use crate::theme::{CONTROL, Palette, Tones};
use crate::widgets::{labelled, pressable};

pub struct ChosenColor {
    offered: Vec<Color>,
    pub color: Color,
}

impl ChosenColor {
    pub fn new(before: Option<&Color>) -> Self {
        let color = before.cloned().unwrap_or_else(usual_color);
        Self {
            offered: offered_colors(&color),
            color,
        }
    }
}

pub fn color_field(
    s: &State,
    p: &Palette,
    chosen: &ChosenColor,
    lens: fn(&mut State) -> Option<&mut ChosenColor>,
) -> El {
    let label = s.phrases.texts.calendars.color;
    let options = chosen.offered.iter().cloned().map(|color| {
        let bar = Tones::of(p, &color).bar;
        let is_chosen = chosen.color == color;
        let ring = if is_chosen { bar } else { bar.alpha(0.0) };
        pressable(
            el().key(format!("color-{}", *color)),
            "radio",
            color.as_str(),
        )
        .checked(is_chosen)
        .size(CONTROL, CONTROL)
        .center()
        .radius(15.0)
        .border(3.0, ring)
        .child(
            el().size(CONTROL - 12.0, CONTROL - 12.0)
                .radius(10.0)
                .fill(bar),
        )
        .on_press(move |s: &mut State| {
            if let Some(chosen) = lens(s) {
                chosen.color = color.clone();
            }
        })
    });
    let options = row()
        .role("radiogroup")
        .label(label)
        .w_full()
        .gap(8.0)
        .flex_wrap()
        .children(options);
    labelled(p, label, options)
}
