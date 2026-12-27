use hytte_core::Date;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, types};
use url::Url;
use utoipa::ToSchema;

use super::answers::Answer;
use super::{EventId, unsent};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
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
    pub call_requested: bool,
}

impl Extras {
    pub fn of_series(all: &[Self]) -> Self {
        all.iter()
            .find(|extras| extras.date.is_none())
            .cloned()
            .unwrap_or_default()
    }

    pub const fn needs_its_calendar(&self) -> bool {
        self.organizer.is_some()
            || self.call_requested
            || !self.guests.is_empty()
            || !self.rooms.is_empty()
            || !self.calls.is_empty()
            || !self.attachments.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Guest {
    pub email: String,
    pub name: Option<String>,
    pub answer: Option<Answer>,
    pub optional: bool,
    pub companions: u32,
    pub comment: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Attachment {
    #[schema(value_type = String)]
    pub url: Url,
    pub title: String,
}

pub async fn copy(db: &mut SqliteConnection, id: EventId, new_id: EventId) -> sqlx::Result<()> {
    unsent::mark(db, new_id).await?;
    let Some(types::Json(all)) = load(db, id).await? else {
        return Ok(());
    };
    let extras = Extras::of_series(&all);
    let copied = Extras {
        url: None,
        call_requested: extras.call_requested || !extras.calls.is_empty(),
        calls: Vec::new(),
        ..extras
    };
    save(db, new_id, vec![copied]).await
}

async fn load(
    db: &mut SqliteConnection,
    id: EventId,
) -> sqlx::Result<Option<types::Json<Vec<Extras>>>> {
    sqlx::query_scalar!(
        r#"SELECT extras AS "extras: types::Json<Vec<Extras>>" FROM imported_events
           WHERE event_id = ?"#,
        id
    )
    .fetch_optional(db)
    .await
}

async fn save(db: &mut SqliteConnection, id: EventId, extras: Vec<Extras>) -> sqlx::Result<()> {
    let extras = types::Json(extras);
    sqlx::query!(
        "UPDATE imported_events SET extras = ? WHERE event_id = ?",
        extras,
        id
    )
    .execute(db)
    .await?;
    Ok(())
}
