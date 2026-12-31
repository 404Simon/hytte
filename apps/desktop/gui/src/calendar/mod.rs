mod agenda;
mod chip;
mod compact_month;
mod header;
mod lanes;
mod month;
mod tile;
mod upcoming;
mod week;

pub use tile::{dated as dated_tile, key as tile_key};
pub use upcoming::panel as agenda_panel;

use hytte_client::Occurrence;
use hytte_client::core::Date;
use jiff::civil::DateTime;
use rune::{El, Tx, col, row, text};

use crate::editor::start_creating;
use crate::shell::Scene;
use crate::state::{State, View};
use crate::theme::{self, Palette, Tones};
use crate::widgets::{DIALOG_WIDTH, Look, button, dialog};

pub fn view(scene: &Scene, width: f32, height: f32) -> El {
    let header_height = header::height(height);
    let rest = height - header_height;
    let content = match scene.state.view {
        View::Month if scene.layout.is_narrow() => compact_month::view(scene, width, rest),
        View::Month => month::view(scene, width, rest),
        View::Week => week::view(scene, width, rest),
        View::Agenda => agenda::view(scene, width, rest),
    };
    col()
        .size(width, height)
        .child(header::view(scene, width, header_height))
        .child(content.key(format!("{:?}", scene.state.view)))
}

pub fn day_dialog(scene: &Scene, day: Date, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let create = button(
        p,
        "create-on-day",
        s.phrases.texts.editor.create,
        Look::Quiet,
    )
    .on_press(move |s: &mut State, tx: &mut Tx| start_creating(s, day, None, tx));
    let events = s.occurrences.iter().filter(|event| is_on(day, event));
    let events: Vec<_> = events.collect();
    let content = col()
        .w_full()
        .gap(8.0)
        .child(tile::list(scene, day, &events))
        .child(create.mt(12.0));
    let title = s.phrases.dates.long_day(day);
    dialog(
        p,
        &title,
        (DIALOG_WIDTH, height),
        |s| s.dialog = None,
        content,
    )
}

fn is_on(day: Date, occurrence: &Occurrence) -> bool {
    occurrence.seen.first_day <= day && day <= occurrence.seen.last_day
}

fn is_past(occurrence: &Occurrence, now: DateTime) -> bool {
    occurrence.seen.end <= now
}

fn is_related(s: &State, occurrence: &Occurrence) -> bool {
    s.opened
        .as_ref()
        .is_some_and(|opened| opened.id().event == occurrence.id().event)
}

fn tones(scene: &Scene, occurrence: &Occurrence) -> Tones {
    let Scene {
        state: s,
        palette: p,
        docked,
        ..
    } = scene;
    let tones = Tones::new(p, &occurrence.source.calendar);
    if is_related(s, occurrence) {
        tones
    } else if *docked && s.opened.is_some() {
        Tones::muted(p, &occurrence.source.calendar)
    } else if is_past(occurrence, s.now) {
        tones.faded(p)
    } else {
        tones
    }
}

fn weekday_row(scene: &Scene, column: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let today = s.today();
    let shows_today = crate::days::is_same_month(s.day, today);
    row().children(hytte_texts::week_of(today).map(|day| {
        let ink = if day == today && shows_today {
            p.accent_text
        } else {
            p.faint
        };
        text(s.phrases.dates.short_weekday(day))
            .font(theme::CHIP)
            .color(ink)
            .w(column)
    }))
}

pub fn nothing(p: &Palette, message: &str) -> El {
    text(message).font(theme::BODY).color(p.faint).py(12.0)
}
