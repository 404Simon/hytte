use hytte_client::types::{
    Access, Answer, Attachment, CalendarId, Call, CallKind, Color, Email, EventId, Language,
    Member, Name, ProjectId, ProjectRole, Role, User, UserId,
};
use hytte_client::{OccurrenceId, ServerAddress, Theme};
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
    CalendarId,
    EventId,
    ProjectId,
    UserId,
    OccurrenceId,
    ServerAddress,
    Date,
    DateTime
);
texts!(Color, Email, Name);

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
