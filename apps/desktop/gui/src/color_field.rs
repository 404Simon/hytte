use hytte_client::types::Color;
use rune::{El, el, row};

use crate::state::State;
use crate::theme::{CONTROL, Palette, Tones};
use crate::widgets::{labelled, pressable};

const COLORS: [&str; 10] = [
    "#e0567a", "#d9483b", "#e08a2a", "#c9a21c", "#7fa62b", "#2f9e5c", "#22a7b0", "#3b82d6",
    "#6a63d9", "#a45bd6",
];
const USUAL: &str = "#3b82d6";

pub struct ChosenColor {
    before: Option<Color>,
    pub color: Color,
}

impl ChosenColor {
    pub fn new(before: Option<&Color>) -> Self {
        Self {
            before: before.cloned(),
            color: before.cloned().unwrap_or_else(|| Color(USUAL.to_owned())),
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
    let before = chosen.before.as_ref().map(|color| color.as_str());
    let unusual = before.filter(|before| !COLORS.contains(before));
    let options = unusual.into_iter().chain(COLORS).map(|color| {
        let bar = Tones::of(p, color).bar;
        let is_chosen = chosen.color.as_str() == color;
        let ring = if is_chosen { bar } else { bar.alpha(0.0) };
        let color = Color(color.to_owned());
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
