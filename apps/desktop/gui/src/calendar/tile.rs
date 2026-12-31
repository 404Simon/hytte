use hytte_client::Occurrence;
use hytte_client::core::Date;
use rune::tok::TextStyle;
use rune::{Color, El, col, el, row, text};

use super::{nothing, tones};
use crate::icons::Icon;
use crate::shell::Scene;
use crate::state::State;
use crate::theme::{self, Palette, SMALL_ICON, Tones, poster, tabular};
use crate::widgets::pressable;

pub fn key(occurrence: &Occurrence) -> String {
    format!("tile-{}", occurrence.id())
}

pub fn view(scene: &Scene, occurrence: &Occurrence) -> El {
    let id = occurrence.id();
    tile(scene, occurrence, times).on_press(move |s: &mut State| s.open(id))
}

pub fn list(scene: &Scene, day: Date, events: &[&Occurrence]) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let has_started = |event: &Occurrence| !event.seen.ribbon && event.seen.start <= s.now;
    let started = events.iter().rposition(|event| has_started(event));
    let last_started = started.filter(|_| day == s.today());
    let tiles = events.iter().enumerate().flat_map(|(index, event)| {
        let mark = (last_started == Some(index)).then(|| now_mark(p));
        std::iter::once(view(scene, event)).chain(mark)
    });
    let nothing = events
        .is_empty()
        .then(|| nothing(p, s.phrases.texts.calendar.nothing));
    col().w_full().gap(8.0).children(nothing).children(tiles)
}

fn now_mark(p: &Palette) -> El {
    el().key("now")
        .w_full()
        .h(2.5)
        .radius(1.25)
        .fill(p.accent)
        .child(
            el().absolute(0.0, -4.25)
                .size(11.0, 11.0)
                .radius(5.5)
                .fill(p.accent),
        )
}

pub fn dated(scene: &Scene, occurrence: &Occurrence) -> El {
    let id = occurrence.id();
    tile(scene, occurrence, date).on_press(move |s: &mut State| s.show_event(id))
}

fn tile(scene: &Scene, occurrence: &Occurrence, when: fn(&State, &Occurrence, &Tones) -> El) -> El {
    let phrases = &scene.state.phrases;
    let tones = tones(scene, occurrence);
    let title = phrases.title(occurrence);
    let place = match occurrence.wording.location.as_str() {
        "" => occurrence.source.calendar.name.as_str(),
        location => location,
    };
    pressable(row().key(key(occurrence)), "button", title)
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
        .child(when(scene.state, occurrence, &tones))
}

fn line(content: String, font: TextStyle, ink: Color) -> El {
    text(content).font(tabular(font)).color(ink)
}

fn date(s: &State, occurrence: &Occurrence, tones: &Tones) -> El {
    let seen = &occurrence.seen;
    let dates = s.phrases.dates;
    let day = if seen.first_day.year() == s.today().year() {
        let weekday = dates.short_weekday(seen.first_day);
        format!("{weekday} {}", dates.short_day(seen.first_day))
    } else {
        dates.long_date(seen.first_day)
    };
    let time = if seen.all_day {
        s.phrases.texts.calendar.all_day.to_owned()
    } else {
        dates.time(seen.start)
    };
    let repeats = occurrence.source.event.repeats();
    let repeats = repeats.then(|| Icon::Repeat.draw(SMALL_ICON).color(tones.soft));
    let time = row().gap(6.0).items_center().children(repeats).child(line(
        time,
        theme::SMALL_STRONG,
        tones.soft,
    ));
    col()
        .items_end()
        .child(line(day, theme::BODY_STRONG, tones.ink))
        .child(time)
}

fn times(s: &State, occurrence: &Occurrence, tones: &Tones) -> El {
    let seen = &occurrence.seen;
    if seen.ribbon {
        return line(s.phrases.times(seen), theme::BODY_STRONG, tones.ink);
    }
    let dates = s.phrases.dates;
    col()
        .items_end()
        .child(line(dates.time(seen.start), theme::BODY_STRONG, tones.ink))
        .child(line(dates.time(seen.end), theme::SMALL_STRONG, tones.soft))
}
