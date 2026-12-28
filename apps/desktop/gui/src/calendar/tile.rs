use hytte_client::Occurrence;
use rune::{El, col, row, text};

use super::tones;
use crate::shell::Scene;
use crate::state::State;
use crate::theme::{self, Tones, poster, tabular};
use crate::widgets::pressable;

pub fn view(scene: &Scene, occurrence: &Occurrence) -> El {
    let phrases = &scene.state.phrases;
    let tones = tones(scene, occurrence);
    let id = occurrence.id();
    let title = phrases.title(occurrence);
    let place = match occurrence.wording.location.as_str() {
        "" => occurrence.source.calendar.name.as_str(),
        location => location,
    };
    pressable(row().key(format!("tile-{id}")), "button", title)
        .w_full()
        .items_center()
        .gap(12.0)
        .px(16.0)
        .py(12.0)
        .radius(17.0)
        .fill(tones.slab)
        .hover_fill(tones.slab.mix(tones.bar, 0.12))
        .press_scale(0.98)
        .child(
            col()
                .grow(1.0)
                .w(0.0)
                .child(text(title).font(poster(26.0)).color(tones.ink).wrap())
                .child(
                    text(place)
                        .font(theme::SMALL_STRONG)
                        .color(tones.soft)
                        .truncate(),
                ),
        )
        .child(times(scene.state, occurrence, &tones))
        .on_press(move |s: &mut State| s.open(id))
}

fn times(s: &State, occurrence: &Occurrence, tones: &Tones) -> El {
    let seen = &occurrence.seen;
    let line = |content: String, font, ink| text(content).font(tabular(font)).color(ink);
    if seen.ribbon {
        return line(s.phrases.times(seen), theme::BODY_STRONG, tones.ink);
    }
    let dates = s.phrases.dates;
    col()
        .items_end()
        .child(line(dates.time(seen.start), theme::BODY_STRONG, tones.ink))
        .child(line(dates.time(seen.end), theme::SMALL_STRONG, tones.soft))
}
