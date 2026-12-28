use std::collections::HashMap;
use std::sync::Arc;

use hytte_client::core::{Date, Range, Zone};
use hytte_client::types::{Member, ProjectId};
use hytte_client::{
    self as client, Deleted, DevicePreferences, Error, Occurrence, OccurrenceId, Scope, own_zone,
};
use hytte_desktop_core::language_of;
use hytte_texts::{Phrases, Texts, start_of_week};
use jiff::civil::DateTime;
use jiff::{Timestamp, ToSpan};
use rune::Tx;

use crate::days::{WEEK, is_same_month, weeks_of_month};
use crate::delete::Deletion;
use crate::editor::Editor;
use crate::link::Link;
use crate::login::Login;
use crate::popup::Popup;

const TOAST_SECONDS: f64 = 6.0;
const SECONDS_PER_MINUTE: i8 = 60;
const AGENDA_DAYS: i32 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Month,
    Week,
    Agenda,
}

impl View {
    pub const ALL: [Self; 3] = [Self::Month, Self::Week, Self::Agenda];

    pub const fn label(self, texts: &'static Texts) -> &'static str {
        let views = &texts.calendar.views;
        match self {
            Self::Month => views.month,
            Self::Week => views.week,
            Self::Agenda => views.agenda,
        }
    }

    fn range(self, day: Date) -> (Date, i32) {
        match self {
            Self::Month => {
                let weeks = weeks_of_month(day);
                let first = weeks.first().copied().unwrap_or(day);
                (first, (weeks.len().try_into().unwrap_or(0) + 1) * WEEK)
            }
            Self::Week => (start_of_week(day), WEEK),
            Self::Agenda => (day, AGENDA_DAYS),
        }
    }
}

pub struct Toast {
    pub text: String,
    pub undo: Option<Undo>,
    until: f64,
}

#[derive(Clone, Copy)]
pub enum Undo {
    Create(OccurrenceId),
    Delete(Deleted),
}

pub enum Dialog {
    Day(Date),
    Editor(Box<Editor>),
    Delete(Deletion),
}

pub struct State {
    link: Link,
    pub data: client::State,
    pub phrases: Phrases,
    pub zone: Zone,
    pub now: DateTime,
    pub view: View,
    pub day: Date,
    pub occurrences: Vec<Occurrence>,
    open_id: Option<OccurrenceId>,
    pub opened: Option<Occurrence>,
    pub dialog: Option<Dialog>,
    pub popup: Option<Popup>,
    pub pressed_at: Option<f32>,
    pub members: HashMap<ProjectId, Vec<Member>>,
    pub login: Login,
    pub toast: Option<Toast>,
}

impl State {
    pub fn new(link: Link) -> Self {
        let data = link.daemon().state();
        let zone = own_zone();
        let now = zone.local(Timestamp::now());
        let mut state = Self {
            link,
            phrases: Phrases::new(language_of(&data)),
            data,
            zone,
            now,
            view: View::Month,
            day: now.date(),
            occurrences: Vec::new(),
            open_id: None,
            opened: None,
            dialog: None,
            popup: None,
            pressed_at: None,
            members: HashMap::new(),
            login: Login::default(),
            toast: None,
        };
        state.refresh();
        state
    }

    pub const fn link(&self) -> &Link {
        &self.link
    }

    pub fn today(&self) -> Date {
        self.now.date()
    }

    pub fn receive(&mut self, data: client::State) {
        if data.session.is_none() {
            self.open_id = None;
            self.dialog = None;
            self.popup = None;
            self.members.clear();
        }
        self.phrases = Phrases::new(language_of(&data));
        self.data = data;
        self.refresh();
        if let Some(opened) = &self.opened {
            self.load_members(opened.source.project.id());
        }
    }

    fn refresh(&mut self) {
        if let Some(occurrences) = self.occurrences_in(self.view, self.day) {
            self.occurrences = occurrences;
        }
        self.opened = self
            .open_id
            .and_then(|id| self.data.copy.occurrence(id, &self.zone));
    }

    fn occurrences_in(&self, view: View, day: Date) -> Option<Vec<Occurrence>> {
        let (first, days) = view.range(day);
        let end = first.checked_add(days.days()).ok()?;
        let range = Range::new(first, end, self.zone.clone()).ok()?;
        let client::State {
            copy, preferences, ..
        } = &self.data;
        Some(copy.occurrences(preferences, &range, &self.zone))
    }

    fn go(&mut self, view: View, day: Date) {
        if let Some(occurrences) = self.occurrences_in(view, day) {
            self.view = view;
            self.day = day;
            self.occurrences = occurrences;
        }
    }

    pub fn show(&mut self, day: Date) {
        self.go(self.view, day);
    }

    pub fn switch_to(&mut self, view: View) {
        self.go(view, self.day);
    }

    pub fn step(&mut self, direction: i32) {
        let distance = match self.view {
            View::Week => direction.weeks(),
            View::Month | View::Agenda => direction.months(),
        };
        let Ok(day) = self.day.checked_add(distance) else {
            return;
        };
        let today = self.today();
        let returns = self.view != View::Week && is_same_month(day, today);
        self.show(if returns { today } else { day });
    }

    pub fn open(&mut self, id: OccurrenceId) {
        self.dialog = None;
        self.open_id = Some(id);
        self.refresh();
        if let Some(opened) = &self.opened {
            self.load_members(opened.source.project.id());
        }
    }

    pub fn close_event(&mut self) {
        self.open_id = None;
        self.opened = None;
    }

    pub fn load_members(&self, project: ProjectId) {
        self.link.run(
            async move |daemon| daemon.api().members(project).await,
            move |s, members, _| {
                if let Ok(members) = members {
                    s.members.insert(project, members);
                }
            },
        );
    }

    pub fn change_preferences(&mut self, change: impl FnOnce(&mut DevicePreferences)) {
        let mut preferences = DevicePreferences::clone(&self.data.preferences);
        change(&mut preferences);
        self.data.preferences = Arc::new(preferences.clone());
        self.refresh();
        self.link.run(
            async move |daemon| daemon.save_preferences(preferences).await,
            |s, saved, tx| {
                if let Err(error) = saved {
                    s.report(&error, &[], tx);
                }
            },
        );
    }

    pub const fn takes_shortcuts(&self) -> bool {
        self.data.session.is_some() && self.dialog.is_none()
    }

    pub fn toast(&mut self, text: String, tx: &mut Tx) {
        self.show_toast(text, None, tx);
    }

    pub fn toast_with_undo(&mut self, text: String, undo: Undo, tx: &mut Tx) {
        self.show_toast(text, Some(undo), tx);
    }

    fn show_toast(&mut self, text: String, undo: Option<Undo>, tx: &mut Tx) {
        let until = tx.clock() + TOAST_SECONDS;
        self.toast = Some(Toast { text, undo, until });
        tx.wake_at(until);
    }

    pub fn undo(&mut self, undo: Undo) {
        self.toast = None;
        self.link.run(
            async move |daemon| match undo {
                Undo::Create(id) => daemon.api().delete(id, Scope::All).await.map(drop),
                Undo::Delete(deleted) => daemon.api().restore(deleted).await,
            },
            |s, undone, tx| {
                if let Err(error) = undone {
                    s.report(&error, &[], tx);
                }
            },
        );
    }

    pub fn report(&mut self, error: &Error, messages: &[(u16, &str)], tx: &mut Tx) {
        self.toast(self.phrases.error(error, messages), tx);
    }

    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let was_shown = self.toast.is_some();
        self.toast.take_if(|toast| toast.until <= clock);
        let mut changed = was_shown && self.toast.is_none();
        let today = self.today();
        if let Some(Dialog::Editor(editor)) = &mut self.dialog {
            changed |= editor.follow_typing(today, &self.phrases);
        }
        let now = self.zone.local(Timestamp::now());
        if (now.date(), now.hour(), now.minute())
            != (self.now.date(), self.now.hour(), self.now.minute())
        {
            let shows_today = self.day == self.today();
            self.now = now;
            if shows_today {
                self.show(now.date());
            }
            changed = true;
        }
        tx.wake_at(clock + f64::from(SECONDS_PER_MINUTE - now.second()));
        changed
    }
}
