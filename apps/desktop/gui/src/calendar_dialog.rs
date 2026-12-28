use std::sync::Arc;

use hytte_client::types::{
    Calendar, CalendarDetails, Color, DefaultReminders, Name, Preferences, ProjectId, Reminders,
};
use hytte_client::{Deleted, Project};
use hytte_texts::fill;
use rune::{El, Tx, col, el, row, text};

use crate::action::Area;
use crate::confirm::Confirm;
use crate::form::{self, Form, Input, Kind};
use crate::reminders::{Chosen, chips, device_hint};
use crate::shell::Scene;
use crate::state::{Dialog, State, Undo};
use crate::theme::{self, CONTROL, Palette, Tones};
use crate::widgets::{
    DIALOG_WIDTH, Look, button, dialog, enabled, labelled, pressable, sidebar_toggle,
};

const COLORS: [&str; 10] = [
    "#e0567a", "#d9483b", "#e08a2a", "#c9a21c", "#7fa62b", "#2f9e5c", "#22a7b0", "#3b82d6",
    "#6a63d9", "#a45bd6",
];
const USUAL_COLOR: &str = "#3b82d6";

pub struct CalendarDialog {
    project: Arc<Project>,
    calendar: Option<Arc<Calendar>>,
    color: Color,
    timed: Chosen,
    all_day: Chosen,
    pub form: Form,
}

impl CalendarDialog {
    pub fn open(project: Arc<Project>, calendar: Option<Arc<Calendar>>) -> Dialog {
        let none = Reminders(Vec::new());
        let reminders = calendar
            .as_ref()
            .map(|calendar| &calendar.preferences.reminders);
        let color = calendar
            .as_ref()
            .map_or(USUAL_COLOR, |calendar| &calendar.color);
        let dialog = Self {
            color: Color(color.to_owned()),
            timed: Chosen::new(reminders.map_or(&none, |usual| &usual.timed), false),
            all_day: Chosen::new(reminders.map_or(&none, |usual| &usual.all_day), true),
            form: Form::new([calendar.as_ref().map_or("", |calendar| &calendar.name)]),
            project,
            calendar,
        };
        Dialog::Calendar(Box::new(dialog))
    }

    fn is_subscribed(&self) -> bool {
        let calendar = self.calendar.as_ref();
        calendar.is_some_and(|calendar| calendar.subscription.is_some())
    }

    fn is_editable(&self) -> bool {
        self.project.is_managed() && !self.is_subscribed()
    }

    fn preferences(&self) -> Preferences {
        let calendar = self.calendar.as_ref();
        Preferences {
            color: calendar.and_then(|calendar| calendar.preferences.color.clone()),
            reminders: DefaultReminders {
                all_day: self.all_day.reminders(),
                timed: self.timed.reminders(),
            },
        }
    }
}

fn current(s: &mut State) -> Option<&mut CalendarDialog> {
    match &mut s.dialog {
        Some(Dialog::Calendar(open)) => Some(open),
        _ => None,
    }
}

pub fn view(scene: &Scene, open: &CalendarDialog, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = s.phrases.texts;
    let title = match &open.calendar {
        None => texts.calendars.create.to_owned(),
        Some(calendar) if open.project.is_managed() => {
            fill(texts.calendars.edit, &[("calendar", &calendar.name)])
        }
        Some(calendar) => calendar.name.to_string(),
    };
    let read_only = open.is_subscribed().then(|| {
        text(texts.subscriptions.read_only)
            .font(theme::BODY)
            .color(p.soft)
            .wrap()
    });
    let shown = open.calendar.as_ref().map(|calendar| {
        let id = calendar.id;
        let is_shown = !s.data.copy.sidebar.hidden_calendars.contains(&id);
        sidebar_toggle(p, texts.sidebar.shown, is_shown).on_press(move |s: &mut State| {
            s.arrange_sidebar(|sidebar| toggle_in(&mut sidebar.hidden_calendars, id));
        })
    });
    let editable = open.is_editable();
    let input = Input::new(texts.calendars.name, Kind::Text);
    let inputs = if editable {
        std::slice::from_ref(&input)
    } else {
        &[]
    };
    let choices = col()
        .w_full()
        .gap(16.0)
        .children(editable.then(|| colors(s, p, open)))
        .child(chips(s, p, texts.reminders.timed, &open.timed, |s| {
            Some(&mut current(s)?.timed)
        }))
        .child(chips(s, p, texts.reminders.all_day, &open.all_day, |s| {
            Some(&mut current(s)?.all_day)
        }))
        .children(device_hint(s, p));
    let form = form::view(
        p,
        &open.form,
        Area::Dialog,
        inputs,
        Some(choices),
        texts.common.save,
        save,
    );
    let content = col()
        .w_full()
        .gap(12.0)
        .children(read_only)
        .children(shown)
        .child(form)
        .children(remove_button(s, p, open));
    let size = (DIALOG_WIDTH, height);
    dialog(p, &title, size, |s| s.dialog = None, content)
}

pub fn toggle_in<Id: PartialEq>(hidden: &mut Vec<Id>, id: Id) {
    if hidden.contains(&id) {
        hidden.retain(|other| *other != id);
    } else {
        hidden.push(id);
    }
}

fn colors(s: &State, p: &Palette, open: &CalendarDialog) -> El {
    let label = s.phrases.texts.calendars.color;
    let own = open.calendar.as_ref().map(|calendar| &*calendar.color);
    let own = own.filter(|own| !COLORS.contains(&own.as_str()));
    let options = own.map(String::as_str).into_iter().chain(COLORS);
    let options = options.map(|color| {
        let bar = Tones::of(p, color).bar;
        let is_chosen = open.color.as_str() == color;
        let ring = if is_chosen { bar } else { bar.alpha(0.0) };
        let chosen = Color(color.to_owned());
        pressable(el().key(format!("color-{color}")), "radio", color)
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
                if let Some(open) = current(s) {
                    open.color = chosen.clone();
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

fn remove_button(s: &State, p: &Palette, open: &CalendarDialog) -> Option<El> {
    let texts = s.phrases.texts;
    open.calendar.as_ref()?;
    let (label, press): (_, fn(&mut State)) = if open.is_editable() {
        (texts.calendars.delete, delete)
    } else if open.project.is_managed() && !open.project.is_personal() {
        (texts.subscriptions.remove, ask_to_remove)
    } else {
        return None;
    };
    let button = button(p, "delete-calendar", label, Look::Danger).w_full();
    Some(enabled(button, !open.form.action.is_running()).on_press(press))
}

fn save(s: &mut State, _: &mut Tx) {
    let Some(open) = current(s) else {
        return;
    };
    let Some([name]) = open.form.values() else {
        return;
    };
    let details = open.is_editable().then(|| CalendarDetails {
        color: open.color.clone(),
        name: Name(name),
    });
    let id = open.calendar.as_ref().map(|calendar| calendar.id);
    let (project, preferences) = (open.project.id(), open.preferences());
    s.perform(
        Area::Dialog,
        &[],
        async move |daemon| {
            let api = daemon.api();
            let id = match (id, details) {
                (Some(id), Some(details)) => {
                    api.change_calendar(project, id, &details).await?;
                    id
                }
                (None, Some(details)) => api.create_calendar(project, &details).await?.id,
                (Some(id), None) => id,
                (None, None) => return Ok(()),
            };
            api.set_preferences(project, id, &preferences).await
        },
        |_, (), _| {},
    );
}

fn delete(s: &mut State) {
    let Some((project, calendar)) = opened(s) else {
        return;
    };
    let id = calendar.id;
    s.perform(
        Area::Dialog,
        &[],
        async move |daemon| daemon.api().delete_calendar(project, id).await,
        move |s, (), tx| {
            let name = [("calendar", calendar.name.as_str())];
            let text = fill(s.phrases.texts.calendars.deleted, &name);
            let deleted = Deleted::Calendar(project, id);
            s.toast_with_undo(text, Undo::Delete(deleted), tx);
        },
    );
}

fn ask_to_remove(s: &mut State) {
    let Some((project, calendar)) = opened(s) else {
        return;
    };
    let id = calendar.id;
    let texts = &s.phrases.texts.subscriptions;
    let title = fill(texts.remove_title, &[("calendar", &calendar.name)]);
    let run = move |s: &mut State| {
        s.perform(
            Area::Dialog,
            &[],
            async move |daemon| daemon.api().delete_calendar(project, id).await,
            |_, (), _| {},
        );
    };
    s.dialog = Some(Confirm::open(title, texts.remove_text, texts.remove, run));
}

fn opened(s: &mut State) -> Option<(ProjectId, Arc<Calendar>)> {
    let open = current(s)?;
    Some((open.project.id(), Arc::clone(open.calendar.as_ref()?)))
}
