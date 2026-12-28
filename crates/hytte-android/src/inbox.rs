use hytte_client::core::{Date, Zone};
use hytte_client::types::{
    Color, EventId, EventInvite, Language, MarkRead, News, NewsId, ProjectInviteId, ReceivedInvite,
};
use hytte_client::{LocalCopy, OccurrenceId, own_zone};
use hytte_texts::{Phrases, fill};
use jiff::Timestamp;

use crate::failure::{Failure, Result};
use crate::hytte::Hytte;
use crate::views::shown_color;

#[derive(uniffi::Record)]
pub struct InboxView {
    pub project_invites: Vec<ProjectInviteView>,
    pub event_invites: Vec<EventInviteView>,
    pub news: Vec<NewsView>,
}

#[derive(uniffi::Record)]
pub struct ProjectInviteView {
    pub id: ProjectInviteId,
    pub title: String,
}

#[derive(uniffi::Record)]
pub struct EventInviteView {
    pub event: EventId,
    pub date: Option<Date>,
    pub next: OccurrenceId,
    pub title: String,
    pub invited: String,
    pub when: String,
    pub repeat: Option<String>,
    pub color: Option<Color>,
}

#[derive(uniffi::Record)]
pub struct NewsView {
    pub id: NewsId,
    pub title: String,
    pub detail: Option<String>,
    pub day: String,
    pub is_read: bool,
    pub occurrence: Option<OccurrenceId>,
}

#[uniffi::export]
impl Hytte {
    #[must_use]
    pub fn inbox(&self, today: Date, language: Language) -> InboxView {
        let copy = self.client.state().copy;
        let phrases = Phrases::new(language);
        let zone = own_zone();
        let inbox = &copy.inbox;
        let projects = inbox.project_invites.iter();
        let events = inbox.event_invites.iter();
        let news = inbox.news.iter();
        InboxView {
            project_invites: projects
                .map(|invite| project_invite(invite, phrases))
                .collect(),
            event_invites: events
                .map(|invite| event_invite(invite, &copy, today, &zone, phrases))
                .collect(),
            news: news
                .map(|news| news_view(news, today, &zone, phrases))
                .collect(),
        }
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl Hytte {
    pub async fn mark_read(&self, until: NewsId) -> Result<()> {
        let marked = self.client.api().mark_read(&MarkRead { until }).await;
        marked.map_err(Failure::new)
    }

    pub async fn accept_project_invite(&self, id: ProjectInviteId) -> Result<()> {
        let accepted = self.client.api().accept_project_invite(id).await;
        accepted.map_err(Failure::new)
    }

    pub async fn decline_project_invite(&self, id: ProjectInviteId) -> Result<()> {
        let declined = self.client.api().decline_project_invite(id).await;
        declined.map_err(Failure::new)
    }
}

fn project_invite(invite: &ReceivedInvite, phrases: Phrases) -> ProjectInviteView {
    ProjectInviteView {
        id: invite.id,
        title: phrases.invitation(&invite.project_name, invite.invited_by.as_ref()),
    }
}

fn event_invite(
    invite: &EventInvite,
    copy: &LocalCopy,
    today: Date,
    zone: &Zone,
    phrases: Phrases,
) -> EventInviteView {
    let texts = &phrases.texts.inbox;
    let schedule = &invite.schedule;
    let next_date = || schedule.next_occurrence(today).date;
    let source = copy.source(invite.event_id);
    EventInviteView {
        event: invite.event_id,
        date: invite.date,
        next: OccurrenceId {
            event: invite.event_id,
            date: invite.date.unwrap_or_else(next_date),
        },
        title: invite.title.to_string(),
        invited: invite.invited_by.as_ref().map_or_else(
            || texts.invited_plain.to_owned(),
            |name| fill(texts.invited, &[("name", name)]),
        ),
        when: phrases.next_date(schedule, today, zone),
        repeat: schedule.repeat().map(|repeat| phrases.repeat(repeat)),
        color: source.map(|source| shown_color(&source.calendar)),
    }
}

fn news_view(news: &News, today: Date, zone: &Zone, phrases: Phrases) -> NewsView {
    let text = phrases.news(news, today, zone);
    let created = Timestamp::from_second(news.created_at).unwrap_or_default();
    NewsView {
        id: news.id,
        title: text.title,
        detail: text.detail,
        day: phrases.dates.short_day(zone.local(created).date()),
        is_read: news.read,
        occurrence: text.occurrence,
    }
}
