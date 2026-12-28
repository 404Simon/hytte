use hytte_client::core::Date;
use hytte_client::types::{Answer, EventId};
use hytte_texts::Texts;
use rune::{El, el, row, text};

use crate::state::State;
use crate::theme::{self, FIELD, Palette, Tones};
use crate::widgets::{enabled, pressable};

pub fn buttons(
    s: &State,
    p: &Palette,
    tones: &Tones,
    event: EventId,
    date: Option<Date>,
    current: Option<Answer>,
) -> El {
    let group = date.map_or_else(|| event.to_string(), |date| format!("{event}-{date}"));
    let is_free = !s.is_running(&group);
    let choices = [Answer::Yes, Answer::Maybe, Answer::No].map(|answer| {
        let label = label(s.phrases.texts, answer);
        let is_given = current == Some(answer);
        let (fill, hover, ink) = if is_given {
            (tones.ink, tones.ink, tones.slab)
        } else {
            (p.panel.alpha(0.55), p.panel.alpha(0.75), p.ink)
        };
        let group = group.clone();
        let button = pressable(el().key(format!("answer-{answer}-{group}")), "radio", label)
            .checked(is_given)
            .h(FIELD)
            .grow(1.0)
            .center()
            .radius(FIELD / 2.0)
            .fill(fill)
            .hover_fill(hover)
            .press_scale(0.97)
            .child(text(label).font(theme::BODY_BOLD).color(ink));
        enabled(button, is_free).on_press(move |s: &mut State| {
            s.run_once(&group, &[], async move |daemon| {
                daemon.api().answer(event, date, answer).await
            });
        })
    });
    row().w_full().mt(24.0).gap(8.0).children(choices)
}

const fn label(texts: &Texts, answer: Answer) -> &'static str {
    let answers = &texts.event.answers;
    match answer {
        Answer::Yes => answers.yes,
        Answer::Maybe => answers.maybe,
        Answer::No => answers.no,
    }
}
