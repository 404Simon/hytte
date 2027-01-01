use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use hytte_client::core::{Date, Range, Zone};
use hytte_client::types::{AccountId, Member, ProjectId, ReceivedInvite, Sidebar};
use hytte_client::{
    self as client, Deleted, DevicePreferences, Error, Import, LocalCopy, Occurrence, OccurrenceId,
    Panel, Scope, Search, own_zone,
};
use hytte_desktop_core::{Daemon, language_of};
use hytte_texts::{Phrases, Texts, start_of_week};
use jiff::civil::DateTime;
use jiff::{Timestamp, ToSpan};
use rune::Tx;

use crate::SIZE;
use crate::action::{Action, Area};
use crate::calendar_dialog::CalendarDialog;
use crate::confirm::Confirm;
use crate::days::{WEEK, is_same_month, weeks_of_month};
use crate::delete::Deletion;
use crate::editor::Editor;
use crate::form::Form;
use crate::import;
use crate::invite::Invite;
use crate::link::Link;
use crate::login::Login;
use crate::order::Item;
use crate::pages::{OpenPage, Page};
use crate::panels::Layout;
use crate::popup::Popup;
use crate::reminders::EventReminders;
use crate::search::{Context, SearchPanel};
use crate::shared_link::SharedLink;
use crate::subscriptions::{NewSubscription, OpenSubscription};

const TOAST_SECONDS: f64 = 6.0;
const SECONDS_PER_MINUTE: i8 = 60;
const SIDEBAR: &str = "sidebar";
const AGENDA_DAYS: i32 = 90;
const UPCOMING_DAYS: i32 = 14;
const DAYS_IN_NARROW_WEEK: i32 = 3;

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
    Calendar(Box<CalendarDialog>),
    Confirm(Confirm),
    Google(AccountId),
    GoogleClient(Form),
    Invite(Invite),
    InvitePerson(Form),
    NewProject(Form),
    NewSubscription(NewSubscription),
    Reminders(EventReminders),
    Search(Box<SearchPanel>),
    SharedLink(SharedLink),
    Subscription(OpenSubscription),
}

impl Dialog {
    pub const fn action(&mut self) -> Option<&mut Action> {
        match self {
            Self::Day(_) | Self::Google(_) | Self::Search(_) | Self::SharedLink(_) => None,
            Self::Editor(editor) => Some(&mut editor.action),
            Self::Delete(deletion) => Some(&mut deletion.action),
            Self::Calendar(open) => Some(&mut open.form.action),
            Self::Confirm(confirm) => Some(&mut confirm.action),
            Self::Invite(invite) => Some(&mut invite.form.action),
            Self::GoogleClient(form) | Self::InvitePerson(form) | Self::NewProject(form) => {
                Some(&mut form.action)
            }
            Self::NewSubscription(open) => Some(&mut open.form.action),
            Self::Reminders(open) => Some(&mut open.action),
            Self::Subscription(open) => Some(&mut open.form.action),
        }
    }

    pub const fn form(&mut self) -> Option<&mut Form> {
        match self {
            Self::Calendar(open) => Some(&mut open.form),
            Self::Invite(invite) => Some(&mut invite.form),
            Self::GoogleClient(form) | Self::InvitePerson(form) | Self::NewProject(form) => {
                Some(form)
            }
            Self::NewSubscription(open) => Some(&mut open.form),
            Self::Subscription(open) => Some(&mut open.form),
            _ => None,
        }
    }
}

pub struct State {
    link: Link,
    width: f32,
    pub data: client::State,
    pub phrases: Phrases,
    pub zone: Zone,
    pub now: DateTime,
    pub view: View,
    pub day: Date,
    pub occurrences: Vec<Occurrence>,
    pub upcoming: Vec<Occurrence>,
    open_id: Option<OccurrenceId>,
    pub opened: Option<Occurrence>,
    pub pages: Vec<OpenPage>,
    pub dialog: Option<Dialog>,
    pub import: Option<Import>,
    pub popup: Option<Popup>,
    pub invites_postponed: bool,
    pub pressed_at: Option<f32>,
    pub drop_target: Option<Item>,
    pub members: HashMap<ProjectId, Vec<Member>>,
    running: HashSet<String>,
    pub login: Login,
    pub toast: Option<Toast>,
}

impl State {
    pub fn new(link: Link, import: Option<Import>) -> Self {
        let data = link.daemon().state();
        let zone = own_zone();
        let now = zone.local(Timestamp::now());
        let mut state = Self {
            link,
            width: SIZE.0,
            phrases: Phrases::new(language_of(&data)),
            data,
            zone,
            now,
            view: View::Month,
            day: now.date(),
            occurrences: Vec::new(),
            upcoming: Vec::new(),
            open_id: None,
            opened: None,
            pages: Vec::new(),
            dialog: None,
            import,
            popup: None,
            invites_postponed: false,
            pressed_at: None,
            drop_target: None,
            members: HashMap::new(),
            running: HashSet::new(),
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

    pub fn receive(&mut self, mut data: client::State) {
        if self.is_running(SIDEBAR) {
            data.copy = Arc::new(LocalCopy {
                sidebar: self.data.copy.sidebar.clone(),
                ..LocalCopy::clone(&data.copy)
            });
        }
        if data.session.is_none() {
            self.open_id = None;
            self.pages.clear();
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
        self.load_page();
        if matches!(self.dialog, Some(Dialog::Search(_))) {
            let index = self.search_index();
            if let Some(Dialog::Search(panel)) = &mut self.dialog {
                panel.index(index);
            }
            self.search_again();
        }
    }

    pub fn search_index(&self) -> Search {
        let projects = self.data.copy.projects.clone();
        Search::new(projects, self.phrases.texts.projects.personal)
    }

    pub fn search_again(&mut self) {
        if let Some(Dialog::Search(panel)) = &mut self.dialog {
            panel.search(&Context {
                own_email: self.data.user().map_or("", |user| &user.email),
                members: &self.members,
                now: self.now,
                zone: &self.zone,
            });
        }
    }

    fn refresh(&mut self) {
        self.go(self.view, self.day);
        let copy = &self.data.copy;
        self.pages.retain(|open| match open.page {
            Page::Project(id) => copy.project(id).is_some(),
            Page::Admin | Page::Inbox | Page::Settings | Page::SharedProject(_) => true,
        });
        self.opened = self
            .open_id
            .and_then(|id| self.data.copy.occurrence(id, &self.zone));
    }

    pub fn resize(&mut self, width: f32) {
        if self.width.to_bits() != width.to_bits() {
            self.width = width;
            self.refresh();
        }
    }

    fn layout(&self) -> Layout {
        Layout::new(self.width, &self.data.preferences.panels)
    }

    pub fn toggle_panel(&mut self, panel: Panel) {
        let is_shown = self.layout().shows(panel);
        self.change_preferences(|device| device.set_panel_open(panel, !is_shown));
    }

    pub fn week(&self, day: Date) -> (Date, i32) {
        if self.layout().is_narrow() {
            (day, DAYS_IN_NARROW_WEEK)
        } else {
            (start_of_week(day), WEEK)
        }
    }

    fn range(&self, view: View, day: Date) -> (Date, i32) {
        match view {
            View::Month => {
                let weeks = weeks_of_month(day);
                let first = weeks.first().copied().unwrap_or(day);
                (first, i32::try_from(weeks.len()).unwrap_or_default() * WEEK)
            }
            View::Week => self.week(day),
            View::Agenda => (day, AGENDA_DAYS),
        }
    }

    pub fn upcoming_from(&self) -> Date {
        let layout = self.layout();
        if self.view == View::Month && layout.is_narrow() && !layout.has_agenda {
            self.day
        } else {
            self.today()
        }
    }

    fn occurrences_in(&self, first: Date, days: i32) -> Option<Vec<Occurrence>> {
        let end = first.checked_add(days.days()).ok()?;
        let range = Range::new(first, end, self.zone.clone()).ok()?;
        let client::State {
            copy, preferences, ..
        } = &self.data;
        Some(copy.occurrences(preferences, &range, &self.zone))
    }

    fn go(&mut self, view: View, day: Date) {
        let (first, days) = self.range(view, day);
        if let Some(occurrences) = self.occurrences_in(first, days) {
            self.view = view;
            self.day = day;
            self.occurrences = occurrences;
        }
        if let Some(upcoming) = self.occurrences_in(self.upcoming_from(), UPCOMING_DAYS) {
            self.upcoming = upcoming;
        }
    }

    pub fn show(&mut self, day: Date) {
        self.pages.clear();
        self.go(self.view, day);
    }

    pub fn switch_to(&mut self, view: View) {
        self.pages.clear();
        self.go(view, self.day);
    }

    pub fn step(&mut self, direction: i32) {
        let distance = match self.view {
            View::Week => (direction * self.week(self.day).1).days(),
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
        self.pages.clear();
        self.dialog = None;
        self.open_id = Some(id);
        self.refresh();
        if let Some(opened) = &self.opened {
            self.load_members(opened.source.project.id());
        }
    }

    pub fn show_event(&mut self, id: OccurrenceId) {
        self.open(id);
        let day = self.opened.as_ref().map(|opened| opened.seen.first_day);
        self.show(day.unwrap_or(id.date));
    }

    pub fn go_to(&mut self, page: Page) {
        if self.pages.last().is_some_and(|open| open.page == page) {
            return;
        }
        self.close_event();
        self.pages.push(OpenPage::new(self, page));
        self.load_page();
    }

    pub fn leave_for_settings(&mut self) {
        self.dialog = None;
        self.go_to(Page::Settings);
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
                    s.search_again();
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

    fn action(&mut self, area: Area) -> Option<&mut Action> {
        match area {
            Area::Login => Some(&mut self.login.action),
            Area::Dialog => self.dialog.as_mut()?.action(),
            Area::Page => Some(&mut self.pages.last_mut()?.form.action),
        }
    }

    pub fn perform<T, Work>(
        &mut self,
        area: Area,
        messages: &[(u16, &'static str)],
        work: impl FnOnce(Arc<Daemon>) -> Work,
        done: impl FnOnce(&mut Self, T, &mut Tx) + Send + 'static,
    ) where
        T: Send + 'static,
        Work: Future<Output = client::Result<T>> + Send + 'static,
    {
        let Some(ticket) = self.action(area).and_then(Action::start) else {
            return;
        };
        let messages = messages.to_vec();
        self.link.run(work, move |s, result, tx| {
            let phrases = s.phrases;
            let waiting = s.action(area).filter(|action| action.runs(&ticket));
            match (result, waiting) {
                (Ok(value), Some(action)) => {
                    action.finish();
                    if area == Area::Dialog {
                        s.dialog = None;
                    }
                    done(s, value, tx);
                }
                (Ok(value), None) => done(s, value, tx),
                (Err(error), Some(action)) => action.fail(phrases.error(&error, &messages)),
                (Err(error), None) => s.report(&error, &messages, tx),
            }
        });
    }

    pub fn is_running(&self, key: &str) -> bool {
        self.running.contains(key)
    }

    pub fn run_once<Work>(
        &mut self,
        key: &str,
        messages: &[(u16, &'static str)],
        work: impl FnOnce(Arc<Daemon>) -> Work,
    ) where
        Work: Future<Output = client::Result<()>> + Send + 'static,
    {
        self.run_once_then(key, messages, work, |_, (), _| {});
    }

    pub fn run_once_then<T, Work>(
        &mut self,
        key: &str,
        messages: &[(u16, &'static str)],
        work: impl FnOnce(Arc<Daemon>) -> Work,
        done: impl FnOnce(&mut Self, T, &mut Tx) + Send + 'static,
    ) where
        T: Send + 'static,
        Work: Future<Output = client::Result<T>> + Send + 'static,
    {
        if !self.running.insert(key.to_owned()) {
            return;
        }
        let (key, messages) = (key.to_owned(), messages.to_vec());
        self.link.run(work, move |s, result, tx| {
            s.running.remove(&key);
            match result {
                Ok(value) => done(s, value, tx),
                Err(error) => s.report(&error, &messages, tx),
            }
        });
    }

    pub fn open_link(&mut self, url: &str, tx: &mut Tx) {
        if tx.open_url(url).is_err() {
            self.toast(self.phrases.texts.errors.unexpected.to_owned(), tx);
        }
    }

    pub fn arrange_sidebar(&mut self, change: impl FnOnce(&mut Sidebar)) {
        let mut copy = LocalCopy::clone(&self.data.copy);
        change(&mut copy.sidebar);
        self.data.copy = Arc::new(copy);
        self.refresh();
        if !self.is_running(SIDEBAR) {
            self.save_sidebar();
        }
    }

    fn save_sidebar(&mut self) {
        self.running.insert(SIDEBAR.to_owned());
        let sidebar = self.data.copy.sidebar.clone();
        let saved = sidebar.clone();
        self.link.run(
            async move |daemon| daemon.arrange_sidebar(sidebar).await,
            move |s, arranged, tx| {
                s.running.remove(SIDEBAR);
                match arranged {
                    Ok(()) if s.data.copy.sidebar != saved => s.save_sidebar(),
                    Ok(()) => {}
                    Err(error) => {
                        s.receive(s.link.daemon().state());
                        s.report(&error, &[], tx);
                    }
                }
            },
        );
    }

    pub fn takes_shortcuts(&self) -> bool {
        self.data.session.is_some() && self.dialog.is_none() && self.asking_invite().is_none()
    }

    pub fn asking_invite(&self) -> Option<&ReceivedInvite> {
        let shows_inbox = self
            .pages
            .last()
            .is_some_and(|open| open.page == Page::Inbox);
        let invites = &self.data.copy.inbox.project_invites;
        invites
            .first()
            .filter(|_| !self.invites_postponed && !shows_inbox && self.dialog.is_none())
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
        changed |= import::start_waiting(self, tx);
        let today = self.today();
        if let Some(Dialog::Editor(editor)) = &mut self.dialog {
            changed |= editor.follow_typing(today, &self.phrases);
        }
        if let Some(Dialog::Search(panel)) = &self.dialog
            && panel.has_new_text()
        {
            self.search_again();
            changed = true;
        }
        let now = self.zone.local(Timestamp::now());
        if (now.date(), now.hour(), now.minute())
            != (self.now.date(), self.now.hour(), self.now.minute())
        {
            let shows_today = self.day == self.today();
            self.now = now;
            self.go(self.view, if shows_today { now.date() } else { self.day });
            changed = true;
        }
        tx.wake_at(clock + f64::from(SECONDS_PER_MINUTE - now.second()));
        changed
    }
}
