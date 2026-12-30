use std::collections::{HashMap, HashSet};
use std::num::NonZeroU32;

use hytte_client::core::{Repeat, RepeatEnd, Rule, Sentence, When};
use hytte_client::types::{
    Access, AccountId, Answer, Attachment, Audience, CalendarDetails, CalendarId, Call, CallKind,
    Color, DefaultReminders, Email, EventId, FinishLogin, GoogleAccount, GoogleCalendar,
    GoogleOverview, InviteId, Language, Member, Name, NewsId, Preferences, ProjectId,
    ProjectInvite, ProjectInviteId, ProjectRole, Reminders, Role, SharedProject, SubscriptionId,
    User, UserId,
};
use hytte_client::{
    AnswerFilter, Deleted, Destination, Draft, EventRequest, Filters, Headers, KnownPerson,
    OccurrenceId, Repetition, Scope, ServerAddress, Theme,
};
use hytte_texts::Person;
use jiff::civil::{Date, DateTime};

macro_rules! ids {
    ($($id:ident),*) => {
        $(uniffi::custom_type!($id, String, {
            remote,
            lower: |id| id.to_string(),
            try_lift: |id| Ok(id.parse()?),
        });)*
    };
}

macro_rules! texts {
    ($($text:ident),*) => {
        $(uniffi::custom_type!($text, String, {
            remote,
            lower: |text| text.0,
            try_lift: |text| Ok($text(text)),
        });)*
    };
}

ids!(
    AccountId,
    CalendarId,
    EventId,
    InviteId,
    NewsId,
    ProjectId,
    ProjectInviteId,
    SubscriptionId,
    UserId,
    OccurrenceId,
    ServerAddress,
    Date,
    DateTime
);
texts!(Color, Email, Name);

uniffi::custom_type!(Rule, String, {
    remote,
    lower: |rule| rule.into(),
    try_lift: |rule| Ok(rule.parse()?),
});

uniffi::custom_type!(Reminders, Vec<i32>, {
    remote,
    lower: |reminders| reminders.0,
    try_lift: |minutes| Ok(Reminders(minutes)),
});

uniffi::custom_type!(NonZeroU32, u32, {
    remote,
    lower: |count| count.get(),
    try_lift: |count| Ok(count.try_into()?),
});

uniffi::custom_type!(Headers, HashMap<String, String>, {
    remote,
    lower: |headers| headers.into(),
    try_lift: |typed| Ok(typed.try_into()?),
});

#[uniffi::remote(Enum)]
pub enum Language {
    De,
    En,
}

#[uniffi::remote(Enum)]
pub enum Role {
    Admin,
    Member,
}

#[uniffi::remote(Enum)]
pub enum ProjectRole {
    Owner,
    Editor,
    Viewer,
}

#[uniffi::remote(Enum)]
pub enum Access {
    Busy,
    Details,
    Edit,
}

#[uniffi::remote(Enum)]
pub enum Answer {
    Yes,
    Maybe,
    No,
}

#[uniffi::remote(Enum)]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[uniffi::remote(Record)]
pub struct User {
    pub email: Email,
    pub id: UserId,
    pub language: Language,
    pub name: Name,
    pub role: Role,
}

#[uniffi::remote(Record)]
pub struct Member {
    pub email: Email,
    pub id: UserId,
    pub name: Name,
    pub role: ProjectRole,
}

#[uniffi::remote(Record)]
pub struct ProjectInvite {
    pub email: Email,
    pub id: ProjectInviteId,
    pub role: ProjectRole,
}

#[uniffi::remote(Record)]
pub struct CalendarDetails {
    pub color: Color,
    pub name: Name,
}

#[uniffi::remote(Record)]
pub struct DefaultReminders {
    pub all_day: Reminders,
    pub timed: Reminders,
}

#[uniffi::remote(Record)]
pub struct Preferences {
    pub color: Option<Color>,
    pub reminders: DefaultReminders,
}

#[uniffi::remote(Enum)]
pub enum CallKind {
    Video,
    Phone,
    More,
}

#[uniffi::remote(Record)]
pub struct Call {
    pub code: Option<String>,
    pub kind: CallKind,
    pub label: Option<String>,
    pub url: String,
}

#[uniffi::remote(Record)]
pub struct Attachment {
    pub title: String,
    pub url: String,
}

#[uniffi::remote(Record)]
pub struct Person {
    pub name: String,
    pub answer: Option<Answer>,
    pub notes: String,
}

#[uniffi::remote(Record)]
pub struct Repeat {
    pub rule: Rule,
    pub end: RepeatEnd,
}

#[uniffi::remote(Enum)]
pub enum RepeatEnd {
    Never,
    Count { count: NonZeroU32 },
    Until { date: Date },
}

#[uniffi::remote(Enum)]
pub enum Audience {
    Everyone,
    Chosen(Vec<UserId>),
}

#[uniffi::remote(Record)]
pub struct Draft {
    pub title: String,
    pub calendar: CalendarId,
    pub all_day: bool,
    pub start: DateTime,
    pub end: DateTime,
    pub repeat: Option<Repeat>,
    pub location: String,
    pub description: String,
    pub audience: Audience,
    pub guests: Vec<String>,
    pub video_call: bool,
}

#[uniffi::remote(Record)]
pub struct EventRequest {
    pub title: String,
    pub location: String,
    pub description: String,
    pub all_day: bool,
    pub start_millis: Option<i64>,
    pub end_millis: Option<i64>,
    pub rule: Option<String>,
}

#[uniffi::remote(Enum)]
pub enum When {
    Day { day: Date },
    Times { start: DateTime, end: DateTime },
}

#[uniffi::remote(Record)]
pub struct Sentence {
    pub title: String,
    pub when: Option<When>,
}

#[uniffi::remote(Enum)]
pub enum Scope {
    This,
    Following,
    All,
}

#[uniffi::remote(Enum)]
pub enum Deleted {
    Calendar(ProjectId, CalendarId),
    Event(EventId),
    Occurrence(OccurrenceId),
}

#[uniffi::remote(Enum)]
pub enum AnswerFilter {
    Any,
    Is(Option<Answer>),
}

#[uniffi::remote(Enum)]
pub enum Repetition {
    Any,
    Repeating,
    Single,
}

#[uniffi::remote(Record)]
pub struct Filters {
    pub calendars: HashSet<CalendarId>,
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub email: Option<String>,
    pub answer: AnswerFilter,
    pub repetition: Repetition,
}

#[uniffi::remote(Record)]
pub struct KnownPerson {
    pub email: String,
    pub name: String,
}

#[uniffi::remote(Record)]
pub struct GoogleOverview {
    pub accounts: Vec<GoogleAccount>,
    pub configured: bool,
}

#[uniffi::remote(Record)]
pub struct GoogleAccount {
    pub email: Email,
    pub expired: bool,
    pub id: AccountId,
}

#[uniffi::remote(Record)]
pub struct GoogleCalendar {
    pub color: Color,
    pub id: String,
    pub name: Name,
    pub subscription_id: Option<SubscriptionId>,
}

#[uniffi::remote(Record)]
pub struct FinishLogin {
    pub code: String,
    pub state: String,
}

#[uniffi::remote(Enum)]
pub enum Destination {
    Event(OccurrenceId),
    Google(Option<FinishLogin>),
}

#[uniffi::remote(Record)]
pub struct SharedProject {
    pub id: ProjectId,
    pub name: Name,
}
