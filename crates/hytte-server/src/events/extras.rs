use hytte_core::Date;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use super::answers::Answer;

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Extras {
    pub date: Option<Date>,
    #[schema(value_type = Option<String>)]
    pub url: Option<Url>,
    pub organizer: Option<String>,
    pub creator: Option<String>,
    pub guests: Vec<Guest>,
    pub rooms: Vec<String>,
    pub calls: Vec<Call>,
    pub attachments: Vec<Attachment>,
    pub private: bool,
    pub free: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Guest {
    pub email: String,
    pub name: Option<String>,
    pub answer: Option<Answer>,
    pub optional: bool,
    pub companions: u32,
    pub comment: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Call {
    pub kind: CallKind,
    #[schema(value_type = String)]
    pub url: Url,
    pub label: Option<String>,
    pub code: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum CallKind {
    Video,
    Phone,
    More,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Attachment {
    #[schema(value_type = String)]
    pub url: Url,
    pub title: String,
}
