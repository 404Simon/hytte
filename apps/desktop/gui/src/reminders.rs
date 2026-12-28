use std::collections::BTreeSet;

use hytte_client::Occurrence;
use hytte_client::types::Reminders;
use hytte_texts::fill;
use rune::{El, Tx, col, el, row, text};

use crate::action::{Action, Area};
use crate::pages::Page;
use crate::shell::Scene;
use crate::state::{Dialog, State};
use crate::theme::{self, CONTROL, Palette};
use crate::widgets::{
    DIALOG_WIDTH, Look, button, dialog, enabled, error_text, labelled, pressable,
};

const HOUR: i32 = 60;
const DAY: i32 = 24 * HOUR;
const TIMED: [i32; 5] = [0, 10, 30, HOUR, DAY];
const ALL_DAY: [i32; 3] = [-9 * HOUR, 6 * HOUR, 6 * DAY + 15 * HOUR];

pub struct EventReminders {
    occurrence: Occurrence,
    chosen: Chosen,
    pub action: Action,
}

pub struct Chosen {
    offered: BTreeSet<i32>,
    picked: BTreeSet<i32>,
    all_day: bool,
}

impl Chosen {
    pub fn new(reminders: &Reminders, all_day: bool) -> Self {
        let usual = if all_day { &ALL_DAY[..] } else { &TIMED[..] };
        Self {
            offered: usual.iter().chain(&reminders.0).copied().collect(),
            picked: reminders.0.iter().copied().collect(),
            all_day,
        }
    }

    pub fn reminders(&self) -> Reminders {
        Reminders(self.picked.iter().copied().collect())
    }

    fn toggle(&mut self, minutes: i32) {
        if !self.picked.remove(&minutes) {
            self.picked.insert(minutes);
        }
    }
}

pub fn of(occurrence: &Occurrence) -> &Reminders {
    let source = &occurrence.source;
    let usual = &source.calendar.preferences.reminders;
    let usual = if source.event.is_all_day() {
        &usual.all_day
    } else {
        &usual.timed
    };
    source.event.data.reminders.as_ref().unwrap_or(usual)
}

pub fn choose(s: &mut State) {
    if let Some(occurrence) = s.opened.clone() {
        let all_day = occurrence.source.event.is_all_day();
        s.dialog = Some(Dialog::Reminders(EventReminders {
            chosen: Chosen::new(of(&occurrence), all_day),
            occurrence,
            action: Action::default(),
        }));
    }
}

pub fn view(scene: &Scene, open: &EventReminders, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = s.phrases.texts;
    let is_free = !open.action.is_running();
    let source = &open.occurrence.source;
    let chips = chips(s, p, texts.reminders.when, &open.chosen, |s| {
        match &mut s.dialog {
            Some(Dialog::Reminders(open)) => Some(&mut open.chosen),
            _ => None,
        }
    });
    let send = enabled(
        button(p, "save", texts.common.save, Look::Primary).w_full(),
        is_free,
    )
    .on_press(save);
    let has_own = source.event.data.reminders.is_some();
    let defaults = has_own.then(|| {
        let name = [("calendar", source.calendar.name.as_str())];
        let label = fill(texts.reminders.use_defaults, &name);
        enabled(button(p, "defaults", &label, Look::Quiet).w_full(), is_free).on_press(reset)
    });
    let error = open.action.error.as_deref();
    let content = col()
        .w_full()
        .gap(16.0)
        .child(chips)
        .children(device_hint(s, p))
        .children(error.map(|error| error_text(p, error).key("error")))
        .child(send)
        .children(defaults);
    let size = (DIALOG_WIDTH, height);
    dialog(p, texts.reminders.title, size, |s| s.dialog = None, content)
}

fn save(s: &mut State) {
    let Some(Dialog::Reminders(open)) = &s.dialog else {
        return;
    };
    let event = open.occurrence.id().event;
    let reminders = open.chosen.reminders();
    s.perform(
        Area::Dialog,
        &[],
        async move |daemon| daemon.api().set_reminders(event, &reminders).await,
        |_, (), _| {},
    );
}

fn reset(s: &mut State) {
    let Some(Dialog::Reminders(open)) = &s.dialog else {
        return;
    };
    let event = open.occurrence.id().event;
    s.perform(
        Area::Dialog,
        &[],
        async move |daemon| daemon.api().reset_reminders(event).await,
        |_, (), _| {},
    );
}

pub fn chips(
    s: &State,
    p: &Palette,
    label: &str,
    reminders: &Chosen,
    lens: fn(&mut State) -> Option<&mut Chosen>,
) -> El {
    let chips = reminders.offered.iter().map(|minutes| {
        let minutes = *minutes;
        let name = s.phrases.reminder(minutes, reminders.all_day);
        let is_chosen = reminders.picked.contains(&minutes);
        let (fill, hover, ink) = if is_chosen {
            (p.ink, p.ink, p.panel)
        } else {
            (p.hover, p.lifted, p.ink)
        };
        let key = format!("remind-{}-{minutes}", reminders.all_day);
        pressable(el().key(key), "checkbox", name.as_str())
            .checked(is_chosen)
            .h(CONTROL)
            .px(16.0)
            .center()
            .radius(CONTROL / 2.0)
            .fill(fill)
            .hover_fill(hover)
            .child(text(name).font(theme::BODY_STRONG).color(ink))
            .on_press(move |s: &mut State| {
                if let Some(chosen) = lens(s) {
                    chosen.toggle(minutes);
                }
            })
    });
    let chips = row().w_full().gap(8.0).flex_wrap().children(chips);
    labelled(p, label, chips)
}

pub fn device_hint(s: &State, p: &Palette) -> Option<El> {
    if s.data.preferences.reminders {
        return None;
    }
    let texts = &s.phrases.texts.reminders;
    let settings = pressable(el().key("open-settings"), "link", texts.open_settings)
        .min_h(24.0)
        .justify_center()
        .child(
            text(texts.open_settings)
                .font(theme::SMALL_STRONG)
                .color(p.accent_text),
        )
        .on_press(|s: &mut State, _: &mut Tx| {
            s.dialog = None;
            s.go_to(Page::Settings);
        });
    let hint = text(texts.device_off).font(theme::SMALL).color(p.soft);
    Some(
        row()
            .gap(6.0)
            .items_center()
            .flex_wrap()
            .child(hint)
            .child(settings),
    )
}
