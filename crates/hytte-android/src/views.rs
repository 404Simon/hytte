use std::sync::Arc;

use hytte_client::types::{
    Access, Answer, Attachment, Calendar, CalendarId, Call, Color, EventId, Extras, Member,
    ProjectId, ProjectRole, User, UserId,
};
use hytte_client::{Occurrence, OccurrenceId, Project, State, Theme};
use hytte_texts::{Person, Phrases};
use jiff::civil::{Date, DateTime};

#[derive(uniffi::Record)]
pub struct Overview {
    pub user: Option<User>,
    pub server: Option<String>,
    pub online: bool,
    pub inbox_count: u32,
    pub theme: Theme,
    pub reminders: bool,
    pub projects: Vec<ProjectView>,
}

#[derive(uniffi::Record)]
pub struct ProjectView {
    pub id: ProjectId,
    pub name: String,
    pub role: ProjectRole,
    pub is_personal: bool,
    pub is_listed: bool,
    pub is_folded: bool,
    pub calendars: Vec<CalendarView>,
}

#[derive(uniffi::Record)]
pub struct CalendarView {
    pub id: CalendarId,
    pub name: String,
    pub color: Color,
    pub is_shown: bool,
    pub is_listed: bool,
    pub takes_events: bool,
    pub access: Option<Access>,
}

#[derive(uniffi::Record)]
pub struct Tile {
    pub id: OccurrenceId,
    pub title: String,
    pub place: String,
    pub color: Color,
    pub times: String,
    pub start: DateTime,
    pub end: DateTime,
    pub first_day: Date,
    pub last_day: Date,
    pub is_ribbon: bool,
    pub is_all_day: bool,
    pub repeats: bool,
}

#[derive(uniffi::Record)]
pub struct EventView {
    pub id: OccurrenceId,
    pub event: EventId,
    pub answered_date: Option<Date>,
    pub first_day: Date,
    pub title: String,
    pub when: String,
    pub location: String,
    pub description: String,
    pub calendar: String,
    pub color: Color,
    pub project: String,
    pub project_id: ProjectId,
    pub repeat: Option<String>,
    pub reminders: Vec<String>,
    pub is_editable: bool,
    pub is_asked: bool,
    pub answer: Option<Answer>,
    pub people: Vec<Person>,
    pub extras: Option<ExtrasView>,
}

#[derive(uniffi::Record)]
pub struct ExtrasView {
    pub attachments: Vec<Attachment>,
    pub call_requested: bool,
    pub calls: Vec<Call>,
    pub creator: Option<String>,
    pub organizer: Option<String>,
    pub rooms: Vec<String>,
    pub free: bool,
    pub private: bool,
    pub url: Option<String>,
}

pub fn overview(state: &State, phrases: Phrases) -> Overview {
    let State {
        session,
        copy,
        preferences,
        online,
    } = state;
    let sidebar = &copy.sidebar;
    let project = |project: &Arc<Project>| {
        let calendar = |calendar: &Arc<Calendar>| CalendarView {
            id: calendar.id,
            name: calendar.name.to_string(),
            color: shown_color(calendar),
            is_shown: preferences.shows(calendar.id),
            is_listed: !sidebar.hidden_calendars.contains(&calendar.id),
            takes_events: project.takes_events(calendar),
            access: calendar.subscription.as_ref().map(|link| link.access),
        };
        ProjectView {
            id: project.id(),
            name: phrases.project_name(project).to_owned(),
            role: project.details.role,
            is_personal: project.is_personal(),
            is_listed: !sidebar.hidden_projects.contains(&project.id()),
            is_folded: preferences.folded_projects.contains(&project.id()),
            calendars: project.calendars.iter().map(calendar).collect(),
        }
    };
    Overview {
        user: state.user().cloned(),
        server: session.as_ref().map(|session| session.server.to_string()),
        online: *online,
        inbox_count: copy.inbox_count().try_into().unwrap_or(u32::MAX),
        theme: preferences.theme,
        reminders: preferences.reminders,
        projects: copy.sorted_projects().iter().map(project).collect(),
    }
}

pub fn tile(occurrence: &Occurrence, phrases: Phrases) -> Tile {
    let Occurrence {
        source,
        seen,
        wording,
    } = occurrence;
    let place = match wording.location.as_str() {
        "" => source.calendar.name.as_str(),
        location => location,
    };
    Tile {
        id: occurrence.id(),
        title: phrases.title(occurrence).to_owned(),
        place: place.to_owned(),
        color: shown_color(&source.calendar),
        times: phrases.times(seen),
        start: seen.start,
        end: seen.end,
        first_day: seen.first_day,
        last_day: seen.last_day,
        is_ribbon: seen.ribbon,
        is_all_day: seen.all_day,
        repeats: source.event.repeats(),
    }
}

pub fn event(
    occurrence: &Occurrence,
    members: &[Member],
    user: UserId,
    phrases: Phrases,
) -> EventView {
    let Occurrence {
        source,
        seen,
        wording,
    } = occurrence;
    let all_day = source.event.is_all_day();
    let reminders = source.reminders().iter();
    let mut asked = occurrence.asked_members(members).into_iter();
    EventView {
        id: occurrence.id(),
        event: occurrence.id().event,
        answered_date: occurrence.answered_date(),
        first_day: seen.first_day,
        title: phrases.title(occurrence).to_owned(),
        when: phrases.when(occurrence),
        location: wording.location.clone(),
        description: wording.description.clone(),
        calendar: source.calendar.name.to_string(),
        color: shown_color(&source.calendar),
        project: phrases.project_name(&source.project).to_owned(),
        project_id: source.project.id(),
        repeat: source
            .event
            .data
            .schedule
            .repeat()
            .map(|repeat| phrases.repeat(repeat)),
        reminders: reminders
            .map(|minutes| phrases.reminder(*minutes, all_day))
            .collect(),
        is_editable: source.is_editable(),
        is_asked: asked.any(|member| member.id == user),
        answer: occurrence.answer_of(user),
        people: phrases.people(occurrence, members),
        extras: occurrence.extras().cloned().map(ExtrasView::from),
    }
}

impl From<Extras> for ExtrasView {
    fn from(extras: Extras) -> Self {
        Self {
            attachments: extras.attachments,
            call_requested: extras.call_requested,
            calls: extras.calls,
            creator: extras.creator,
            organizer: extras.organizer,
            rooms: extras.rooms,
            free: extras.free,
            private: extras.private,
            url: extras.url,
        }
    }
}

fn shown_color(calendar: &Calendar) -> Color {
    let own = calendar.preferences.color.as_ref();
    own.unwrap_or(&calendar.color).clone()
}
