mod form;
mod time_input;

use std::num::NonZeroU32;
use std::sync::Arc;

use hytte_client::core::{Date, Repeat, RepeatEnd, SentenceReader, When};
use hytte_client::types::{Audience, Calendar, CalendarId, ProjectKind};
use hytte_client::{Draft, Occurrence, OccurrenceId, Project, Scope, next_hour};
use hytte_texts::{Phrases, fill};
use jiff::ToSpan;
use jiff::civil::DateTime;
use rune::{TextEdit, Tx};

use crate::action::Action;
use crate::state::{Dialog, State, Undo};
use time_input::TimeInput;

pub use form::{scope_buttons, view};

const CONFLICT: u16 = 409;
const INVALID: u16 = 422;
const TITLE: &str = "event-title";
const USUAL_COUNT: NonZeroU32 = NonZeroU32::new(10).expect("ten is not zero");

pub struct Editor {
    before: Option<Occurrence>,
    initial: Draft,
    draft: Draft,
    reader: Option<SentenceReader>,
    when: Option<When>,
    title: TextEdit,
    location: TextEdit,
    description: TextEdit,
    guest: TextEdit,
    starts: TimeInput,
    ends: TimeInput,
    count: TextEdit,
    choosing: bool,
    action: Action,
}

impl Editor {
    fn new(before: Option<Occurrence>, draft: Draft, phrases: &Phrases) -> Self {
        let count = match &draft.repeat {
            Some(Repeat {
                end: RepeatEnd::Count { count },
                ..
            }) => *count,
            _ => USUAL_COUNT,
        };
        Self {
            before,
            initial: draft.clone(),
            reader: None,
            when: None,
            title: TextEdit::new(draft.title.as_str()),
            location: TextEdit::new(draft.location.as_str()),
            description: TextEdit::new(draft.description.as_str()),
            guest: TextEdit::default(),
            starts: TimeInput::new(phrases.dates.time(draft.start)),
            ends: TimeInput::new(phrases.dates.time(draft.end)),
            count: TextEdit::new(count.to_string()),
            choosing: false,
            action: Action::default(),
            draft,
        }
    }

    pub fn follow_typing(&mut self, today: Date, phrases: &Phrases) -> bool {
        let before = self.draft.clone();
        self.read_title(today, phrases);
        if let Some(time) = self.starts.typed() {
            self.draft.move_to(
                self.draft
                    .start
                    .with()
                    .time(time)
                    .build()
                    .unwrap_or(self.draft.start),
            );
            self.ends = TimeInput::new(phrases.dates.time(self.draft.end));
        }
        if let Some(time) = self.ends.typed() {
            self.draft.end = self.draft.end.date().to_datetime(time);
        }
        if let Some(Repeat {
            end: RepeatEnd::Count { count },
            ..
        }) = &mut self.draft.repeat
            && let Ok(typed) = self.count.text.trim().parse()
        {
            *count = typed;
        }
        self.draft != before
    }

    fn read_title(&mut self, today: Date, phrases: &Phrases) {
        let typed = self.title.text.trim();
        let Some(reader) = &self.reader else {
            typed.clone_into(&mut self.draft.title);
            return;
        };
        let sentence = reader.read(typed, today, self.initial.start.date());
        self.draft.title = if sentence.title.is_empty() {
            typed.to_owned()
        } else {
            sentence.title
        };
        if sentence.when != self.when {
            self.when = sentence.when;
            if let Some(when) = sentence.when {
                self.draft.follow(when);
                self.show_times(phrases);
            }
        }
    }

    fn show_times(&mut self, phrases: &Phrases) {
        self.starts = TimeInput::new(phrases.dates.time(self.draft.start));
        self.ends = TimeInput::new(phrases.dates.time(self.draft.end));
    }

    fn is_valid(&self) -> bool {
        let count = self.count.text.trim().parse::<NonZeroU32>();
        let counts = matches!(
            &self.draft.repeat,
            Some(Repeat {
                end: RepeatEnd::Count { .. },
                ..
            })
        );
        let has_times = self.draft.all_day || (self.starts.is_valid() && self.ends.is_valid());
        has_times && (!counts || count.is_ok())
    }

    fn finished(&self, invites_by_email: bool) -> Draft {
        let mut draft = Draft {
            location: self.location.text.clone(),
            description: self.description.text.clone(),
            ..self.draft.clone()
        };
        if invites_by_email {
            draft.add_guest(&self.guest.text);
        } else {
            draft.guests.clone_from(&self.initial.guests);
            draft.video_call = self.initial.video_call;
        }
        draft
    }

    fn projects(&self, s: &State) -> Vec<Arc<Project>> {
        let projects = s.data.copy.editable_projects();
        let Some(before) = &self.before else {
            return projects;
        };
        let current = &before.source.calendar;
        let is_target = |calendar: &Calendar| {
            let subscription = |calendar: &Calendar| Some(calendar.subscription.as_ref()?.id);
            calendar.id == current.id
                || subscription(calendar).is_none_or(|id| Some(id) != subscription(current))
        };
        projects
            .iter()
            .map(|project| project.with_calendars(is_target))
            .collect()
    }

    fn project(&self, s: &State) -> Option<Arc<Project>> {
        let has_calendar = |project: &Arc<Project>| {
            let mut calendars = project.calendars.iter();
            calendars.any(|calendar| calendar.id == self.draft.calendar)
        };
        s.data
            .copy
            .projects
            .iter()
            .find(|project| has_calendar(project))
            .cloned()
    }

    fn invites_by_email(&self, project: &Project) -> bool {
        let mut calendars = project.calendars.iter();
        let calendar = calendars.find(|calendar| calendar.id == self.draft.calendar);
        project.details.kind == ProjectKind::Personal
            && calendar.is_some_and(|calendar| calendar.subscription.is_some())
    }
}

pub fn start_creating(s: &mut State, day: Date, start: Option<DateTime>, tx: &mut Tx) {
    let Some(calendar) = s.data.copy.default_calendar() else {
        s.toast(s.phrases.texts.editor.no_calendar.to_owned(), tx);
        return;
    };
    let draft = Draft::new(
        start.unwrap_or_else(|| next_hour(day, s.now)),
        start.is_none(),
        calendar.id,
    );
    let mut editor = Editor::new(None, draft, &s.phrases);
    editor.reader = SentenceReader::new(s.phrases.sentence_words()).ok();
    open(s, editor, tx);
}

pub fn start_changing(s: &mut State, tx: &mut Tx) {
    if let Some(occurrence) = s.opened.clone() {
        let draft = Draft::of(&occurrence);
        open(s, Editor::new(Some(occurrence), draft, &s.phrases), tx);
    }
}

fn open(s: &mut State, editor: Editor, tx: &mut Tx) {
    let project = editor.project(s);
    s.dialog = Some(Dialog::Editor(Box::new(editor)));
    if let Some(project) = project {
        s.load_members(project.id());
    }
    tx.focus_when_shown(TITLE, false);
}

fn current(s: &mut State) -> Option<&mut Editor> {
    match &mut s.dialog {
        Some(Dialog::Editor(editor)) => Some(editor),
        _ => None,
    }
}

fn change(s: &mut State, change: impl FnOnce(&mut Draft)) {
    let phrases = s.phrases;
    if let Some(editor) = current(s) {
        change(&mut editor.draft);
        editor.show_times(&phrases);
    }
}

fn choose_calendar(s: &mut State, id: CalendarId) {
    let project_of = |s: &mut State| {
        let Some(Dialog::Editor(editor)) = &s.dialog else {
            return None;
        };
        Some(editor.project(s)?.id())
    };
    let before = project_of(s);
    change(s, |draft| draft.calendar = id);
    let after = project_of(s);
    if after != before
        && let Some(project) = after
    {
        change(s, |draft| draft.audience = Audience::Everyone);
        s.load_members(project);
    }
}

fn add_guest(s: &mut State) {
    if let Some(editor) = current(s) {
        editor.draft.add_guest(&editor.guest.text);
        editor.guest = TextEdit::default();
    }
}

fn submit(s: &mut State, tx: &mut Tx) {
    let (today, phrases) = (s.today(), s.phrases);
    let Some(editor) = current(s) else {
        return;
    };
    editor.follow_typing(today, &phrases);
    if editor.draft.title.is_empty() {
        tx.focus(TITLE, true);
        return;
    }
    if !editor.is_valid() {
        editor.action.error = Some(phrases.texts.editor.invalid.to_owned());
        return;
    }
    let Some(occurrence) = &editor.before else {
        save(s, Scope::All);
        return;
    };
    let repeats = occurrence.source.event.repeats();
    if finished(s).is_none() {
        s.dialog = None;
    } else if repeats {
        if let Some(editor) = current(s) {
            editor.choosing = true;
        }
    } else {
        save(s, Scope::All);
    }
}

fn finished(s: &State) -> Option<Draft> {
    let Some(Dialog::Editor(editor)) = &s.dialog else {
        return None;
    };
    let project = editor.project(s)?;
    let draft = editor.finished(editor.invites_by_email(&project));
    (editor.before.is_none() || draft != editor.initial).then_some(draft)
}

fn save(s: &mut State, scope: Scope) {
    let zone = s.zone.clone();
    let Some(draft) = finished(s) else {
        return;
    };
    let Some(editor) = current(s) else {
        return;
    };
    if !editor.action.start() {
        return;
    }
    if let Some(occurrence) = editor.before.clone() {
        s.link().run(
            async move |daemon| daemon.api().change(&occurrence, &draft, scope, &zone).await,
            |s, changed, tx| match changed {
                Ok(id) => {
                    s.dialog = None;
                    s.open(id);
                    s.toast(s.phrases.texts.editor.changed.to_owned(), tx);
                }
                Err(error) => fail(s, &error),
            },
        );
    } else {
        let (day, calendar) = (draft.start.date(), draft.calendar);
        s.link().run(
            async move |daemon| daemon.api().create(&draft, &zone).await,
            move |s, created, tx| match created {
                Ok(event) => {
                    s.dialog = None;
                    s.show(day);
                    let name = calendar_name(s, calendar);
                    let text = fill(s.phrases.texts.editor.created, &[("calendar", &name)]);
                    let undo = Undo::Create(OccurrenceId { event, date: day });
                    s.toast_with_undo(text, undo, tx);
                }
                Err(error) => fail(s, &error),
            },
        );
    }
}

fn fail(s: &mut State, error: &hytte_client::Error) {
    let texts = &s.phrases.texts.editor;
    let messages = [(CONFLICT, texts.cannot_move), (INVALID, texts.invalid)];
    let message = s.phrases.error(error, &messages);
    if let Some(editor) = current(s) {
        editor.action.fail(message);
    }
}

fn calendar_name(s: &State, id: CalendarId) -> String {
    let mut calendars = s
        .data
        .copy
        .projects
        .iter()
        .flat_map(|project| &project.calendars);
    let calendar = calendars.find(|calendar| calendar.id == id);
    calendar.map_or_else(String::new, |calendar| calendar.name.to_string())
}

fn end_of(kind: EndKind, first_day: Date) -> RepeatEnd {
    match kind {
        EndKind::Never => RepeatEnd::Never,
        EndKind::Until => RepeatEnd::Until {
            date: first_day.saturating_add(1.month()),
        },
        EndKind::Count => RepeatEnd::Count { count: USUAL_COUNT },
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EndKind {
    Never,
    Until,
    Count,
}

impl From<RepeatEnd> for EndKind {
    fn from(end: RepeatEnd) -> Self {
        match end {
            RepeatEnd::Never => Self::Never,
            RepeatEnd::Until { .. } => Self::Until,
            RepeatEnd::Count { .. } => Self::Count,
        }
    }
}
