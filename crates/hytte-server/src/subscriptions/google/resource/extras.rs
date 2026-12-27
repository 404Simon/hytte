use std::collections::BTreeSet;

use hytte_core::Date;
use serde_json::{Map, Value, json};
use url::Url;
use uuid::Uuid;

use super::{Attendee, Conference, EntryPoint, File, Person, Resource};
use crate::events::{Attachment, Call, CallKind, Extras, Guest};

impl Resource {
    pub(super) fn extras(&self, date: Option<Date>) -> Extras {
        let (rooms, people): (Vec<_>, Vec<_>) = self
            .attendees
            .iter()
            .filter(|attendee| !attendee.is_self)
            .partition(|attendee| attendee.resource);
        let creator = Some(&self.creator).filter(|person| person.email != self.organizer.email);
        Extras {
            date,
            url: web_link(&self.html_link),
            organizer: self.organizer.other_name(),
            creator: creator.and_then(Person::other_name),
            guests: people.into_iter().map(Attendee::guest).collect(),
            rooms: rooms.into_iter().map(Attendee::name_or_email).collect(),
            calls: self.calls(),
            attachments: self.attachments.iter().filter_map(File::read).collect(),
            private: self.is_private(),
            free: self.is_free(),
            call_requested: self.conference_data.is_pending(),
        }
    }

    fn calls(&self) -> Vec<Call> {
        let entry_points = &self.conference_data.entry_points;
        let calls: Vec<_> = entry_points.iter().filter_map(EntryPoint::read).collect();
        if !calls.is_empty() {
            return calls;
        }
        web_link(&self.hangout_link)
            .map(|url| Call {
                kind: CallKind::Video,
                url,
                label: None,
                code: None,
            })
            .into_iter()
            .collect()
    }
}

fn web_link(text: &str) -> Option<Url> {
    let url: Url = text.parse().ok()?;
    ["http", "https"].contains(&url.scheme()).then_some(url)
}

impl Person {
    fn other_name(&self) -> Option<String> {
        if self.is_self || self.email.is_empty() {
            return None;
        }
        Some(self.display_name.as_ref().unwrap_or(&self.email).clone())
    }
}

impl Conference {
    fn is_pending(&self) -> bool {
        self.create_request.status.status_code == "pending"
    }
}

impl EntryPoint {
    fn read(&self) -> Option<Call> {
        let (kind, url) = match self.kind.as_str() {
            "video" => (CallKind::Video, web_link(&self.uri)?),
            "more" => (CallKind::More, web_link(&self.uri)?),
            "phone" => {
                let url: Url = self.uri.parse().ok()?;
                (
                    CallKind::Phone,
                    Some(url).filter(|url| url.scheme() == "tel")?,
                )
            }
            _ => return None,
        };
        let code = [
            &self.pin,
            &self.passcode,
            &self.password,
            &self.access_code,
            &self.meeting_code,
        ];
        Some(Call {
            kind,
            url,
            label: self.label.clone(),
            code: code.into_iter().flatten().next().cloned(),
        })
    }
}

impl File {
    fn read(&self) -> Option<Attachment> {
        Some(Attachment {
            url: web_link(&self.file_url)?,
            title: self.title.clone(),
        })
    }
}

impl Attendee {
    fn guest(&self) -> Guest {
        Guest {
            email: self.email.to_lowercase(),
            name: self.display_name.clone(),
            answer: self.answer(),
            optional: self.optional,
            companions: self.additional_guests,
            comment: self.comment.clone(),
        }
    }

    fn name_or_email(&self) -> String {
        self.display_name.as_ref().unwrap_or(&self.email).clone()
    }
}

pub fn write_extras(after: &Extras, before: &Extras, current: &Value) -> Map<String, Value> {
    let mut fields = Map::new();
    if let Some(attendees) = write_guests(&after.guests, &before.guests, current) {
        fields.insert("attendees".to_owned(), attendees);
    }
    if after.call_requested && current.get("conferenceData").is_none() {
        let request = json!({
            "createRequest": {
                "requestId": Uuid::now_v7(),
                "conferenceSolutionKey": { "type": "hangoutsMeet" },
            },
        });
        fields.insert("conferenceData".to_owned(), request);
    }
    if before.has_call() && !after.has_call() {
        fields.insert("conferenceData".to_owned(), Value::Null);
    }
    if after.attachments != before.attachments {
        let files = after
            .attachments
            .iter()
            .map(|Attachment { url, title }| json!({ "fileUrl": url, "title": title }));
        fields.insert("attachments".to_owned(), files.collect());
    }
    if after.private != before.private {
        let visibility = if after.private { "private" } else { "default" };
        fields.insert("visibility".to_owned(), visibility.into());
    }
    if after.free != before.free {
        let transparency = if after.free { "transparent" } else { "opaque" };
        fields.insert("transparency".to_owned(), transparency.into());
    }
    fields
}

fn write_guests(after: &[Guest], before: &[Guest], current: &Value) -> Option<Value> {
    let emails = |guests: &[Guest]| -> BTreeSet<String> {
        guests.iter().map(|guest| guest.email.clone()).collect()
    };
    let (wanted, known) = (emails(after), emails(before));
    if wanted == known {
        return None;
    }
    let mut attendees = current
        .get("attendees")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let email_of = |attendee: &Value| Some(attendee.get("email")?.as_str()?.to_lowercase());
    attendees.retain(|attendee| {
        email_of(attendee).is_none_or(|email| wanted.contains(&email) || !known.contains(&email))
    });
    let invited: BTreeSet<_> = attendees.iter().filter_map(email_of).collect();
    let added = after.iter().filter(|guest| !invited.contains(&guest.email));
    attendees.extend(added.map(|guest| {
        json!({
            "email": guest.email,
            "displayName": guest.name,
            "optional": guest.optional,
        })
    }));
    Some(attendees.into())
}
