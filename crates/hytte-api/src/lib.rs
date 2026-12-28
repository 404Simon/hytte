use hytte_core::Date;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[expect(clippy::large_enum_variant, reason = "typify generates this code")]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/types.rs"));
}

pub use generated::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub revision: i64,
    pub role: ProjectRole,
    #[serde(flatten)]
    pub kind: ProjectKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct News {
    pub id: NewsId,
    pub project_id: ProjectId,
    pub item_id: Uuid,
    pub date: Option<Date>,
    pub caused_by: Option<Name>,
    pub created_at: i64,
    pub read: bool,
    pub content: NewsContent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum NewsContent {
    Calendar(CalendarNews),
    Event(Box<EventNews>),
}
