use std::collections::BTreeSet;

use hytte_core::Date;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, types};
use url::Url;
use utoipa::ToSchema;

use super::answers::Answer;
use super::{EventId, unsent};
use crate::error::ApiError;
use crate::users::Email;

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

    fn has_video_call(&self) -> bool {
        self.calls.iter().any(|call| call.kind == CallKind::Video)
    }

    pub const fn has_call(&self) -> bool {
        self.call_requested || !self.calls.is_empty()
    }

    pub const fn needs_its_calendar(&self) -> bool {
        self.organizer.is_some()
            || self.has_call()
            || !self.guests.is_empty()
            || !self.rooms.is_empty()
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

impl Guest {
    fn new(email: &Email) -> Self {
        Self {
            email: email.as_str().to_owned(),
            name: None,
            answer: None,
            optional: false,
            companions: 0,
            comment: String::new(),
        }
    }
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

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ChangeExtras {
    guests: Option<BTreeSet<Email>>,
    video_call: Option<bool>,
}

impl ChangeExtras {
    fn apply(self, extras: &mut Extras) {
        if let Some(mut wanted) = self.guests {
            extras.guests.retain(|guest| {
                guest
                    .email
                    .parse()
                    .is_ok_and(|email: Email| wanted.remove(&email))
            });
            extras.guests.extend(wanted.iter().map(Guest::new));
        }
        match self.video_call {
            Some(true) => extras.call_requested = !extras.has_video_call(),
            Some(false) => {
                extras.call_requested = false;
                extras.calls.clear();
            }
            None => {}
        }
    }
}

pub async fn change(
    db: &mut SqliteConnection,
    id: EventId,
    changes: ChangeExtras,
) -> Result<(), ApiError> {
    if !is_in_personal_project(db, id).await? {
        return Err(ApiError::Forbidden);
    }
    unsent::mark(db, id).await?;
    let types::Json(mut all) = load(db, id).await?.ok_or(ApiError::Forbidden)?;
    let series = all.iter().position(|extras| extras.date.is_none());
    let mut series = series.map_or_default(|position| all.swap_remove(position));
    changes.apply(&mut series);
    all.push(series);
    save(db, id, all).await?;
    Ok(())
}

async fn is_in_personal_project(db: &mut SqliteConnection, id: EventId) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS(
             SELECT 1 FROM events
             JOIN calendars ON calendars.id = calendar_id
             JOIN projects ON projects.id = project_id
             WHERE events.id = ? AND personal_of IS NOT NULL
           ) AS "personal!: bool""#,
        id
    )
    .fetch_one(db)
    .await
}

pub async fn copy(db: &mut SqliteConnection, id: EventId, new_id: EventId) -> sqlx::Result<()> {
    unsent::mark(db, new_id).await?;
    let Some(types::Json(all)) = load(db, id).await? else {
        return Ok(());
    };
    let extras = Extras::of_series(&all);
    let copied = Extras {
        url: None,
        call_requested: extras.has_call(),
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
