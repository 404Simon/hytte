use hytte_api::{
    Answer, ChangeEvent, ChangeExtras, ChangeFollowing, Changes, CreateEvent, Email, EventId,
    GiveAnswer, Text,
};
use hytte_core::{Date, Schedule, Span, Zone};
use uuid::Uuid;

use crate::client::Client;
use crate::draft::Draft;
use crate::error::{Error, Result};
use crate::occurrence::{Occurrence, OccurrenceId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    This,
    Following,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deleted {
    Event(EventId),
    Occurrence(OccurrenceId),
}

impl Occurrence {
    #[must_use]
    pub fn scopes(&self) -> Vec<Scope> {
        let schedule = &self.source.event.data.schedule;
        if !schedule.repeats() {
            vec![Scope::All]
        } else if self.seen.date == schedule.span().first_day() {
            vec![Scope::This, Scope::All]
        } else {
            vec![Scope::This, Scope::Following, Scope::All]
        }
    }

    #[must_use]
    pub fn scopes_for(&self, before: &Draft, after: &Draft) -> Vec<Scope> {
        let whole_series = before.repeat != after.repeat
            || before.calendar != after.calendar
            || changed_extras(before, after).is_some();
        let mut scopes = self.scopes();
        scopes.retain(|scope| *scope != Scope::This || !whole_series);
        scopes
    }
}

impl Client {
    pub async fn create_event(&self, draft: &Draft, zone: &Zone) -> Result<EventId> {
        let id = new_event_id();
        let extras = (!draft.guests.is_empty() || draft.video_call).then(|| ChangeExtras {
            guests: Some(emails(&draft.guests)),
            video_call: Some(draft.video_call),
        });
        let event = CreateEvent {
            id,
            calendar_id: draft.calendar,
            title: Text(draft.title.clone()),
            location: Some(Text(draft.location.clone())),
            description: Some(Text(draft.description.clone())),
            audience: Some(draft.audience.clone()),
            schedule: Schedule::new(draft.span(zone)?, draft.repeat.clone())?,
            extras,
        };
        let api = self.api()?;
        self.change(api.create_event(&event)).await?;
        Ok(id)
    }

    pub async fn change_event(
        &self,
        occurrence: &Occurrence,
        after: &Draft,
        scope: Scope,
        zone: &Zone,
    ) -> Result<OccurrenceId> {
        let before = &Draft::of(occurrence);
        let edit = Edit::new(before, after, zone)?;
        let OccurrenceId { event: id, date } = occurrence.id();
        let schedule = &occurrence.source.event.data.schedule;
        let new_date = edit.span.as_ref().map_or(date, |_| after.start.date());
        let api = self.api()?;
        match scope {
            Scope::This => {
                self.change(api.change_occurrence(id, date, &edit.of_one()))
                    .await?;
                Ok(occurrence.id())
            }
            Scope::Following => {
                let (_, later) = schedule
                    .split(date)
                    .ok_or(hytte_core::InvalidSchedule::StartNotInRepeat)?;
                let new_id = new_event_id();
                let changes = ChangeFollowing {
                    new_id,
                    changes: edit.of_series(&later, date)?,
                };
                self.change(api.change_following(id, date, &changes))
                    .await?;
                Ok(OccurrenceId {
                    event: new_id,
                    date: new_date,
                })
            }
            Scope::All => {
                self.change(api.change_event(id, &edit.of_series(schedule, date)?))
                    .await?;
                Ok(OccurrenceId {
                    event: id,
                    date: new_date,
                })
            }
        }
    }

    pub async fn delete_event(&self, occurrence: OccurrenceId, scope: Scope) -> Result<Deleted> {
        let OccurrenceId { event: id, date } = occurrence;
        let api = self.api()?;
        match scope {
            Scope::This => {
                self.change(api.delete_occurrence(id, date)).await?;
                Ok(Deleted::Occurrence(occurrence))
            }
            Scope::Following => {
                let new_id = new_event_id();
                self.change(api.delete_following(id, date, new_id)).await?;
                Ok(Deleted::Event(new_id))
            }
            Scope::All => {
                self.change(api.delete_event(id)).await?;
                Ok(Deleted::Event(id))
            }
        }
    }

    pub async fn restore(&self, deleted: Deleted) -> Result<()> {
        let api = self.api()?;
        match deleted {
            Deleted::Event(id) => self.change(api.restore_event(id)).await,
            Deleted::Occurrence(OccurrenceId { event, date }) => {
                self.change(api.restore_occurrence(event, date)).await
            }
        }
    }

    pub async fn answer(&self, event: EventId, date: Option<Date>, answer: Answer) -> Result<()> {
        let api = self.api()?;
        self.change(api.answer(event, date, &GiveAnswer { answer }))
            .await
    }
}

struct Edit<'a> {
    before: &'a Draft,
    after: &'a Draft,
    span: Option<Span>,
}

impl<'a> Edit<'a> {
    fn new(before: &'a Draft, after: &'a Draft, zone: &Zone) -> Result<Self> {
        let span = after.span(zone)?;
        Ok(Self {
            before,
            after,
            span: (before.span(zone)? != span).then_some(span),
        })
    }

    fn changed<T: PartialEq + Clone>(&self, field: impl Fn(&Draft) -> &T) -> Option<T> {
        let after = field(self.after);
        (field(self.before) != after).then(|| after.clone())
    }

    fn of_one(&self) -> Changes {
        Changes {
            title: self.changed(|draft| &draft.title).map(Text),
            location: self.changed(|draft| &draft.location).map(Text),
            description: self.changed(|draft| &draft.description).map(Text),
            audience: self.changed(|draft| &draft.audience),
            span: self.span.clone(),
        }
    }

    fn of_series(&self, schedule: &Schedule, date: Date) -> Result<ChangeEvent> {
        let Changes {
            title,
            location,
            description,
            audience,
            ..
        } = self.of_one();
        Ok(ChangeEvent {
            title,
            location,
            description,
            audience,
            calendar_id: self.changed(|draft| &draft.calendar),
            schedule: self.reschedule(schedule, date)?,
            extras: changed_extras(self.before, self.after),
        })
    }

    fn reschedule(&self, schedule: &Schedule, date: Date) -> Result<Option<Schedule>> {
        let repeat = self.changed(|draft| &draft.repeat);
        if repeat.is_none() && self.span.is_none() {
            return Ok(None);
        }
        let repeat = repeat.unwrap_or_else(|| schedule.repeat().cloned());
        let mut once = Schedule::from(schedule.span().clone());
        if let Some(span) = &self.span {
            once = once.moved(date, span)?;
        }
        let rescheduled = Schedule::new(once.span().clone(), repeat).map_err(Error::Schedule)?;
        Ok(Some(rescheduled))
    }
}

fn changed_extras(before: &Draft, after: &Draft) -> Option<ChangeExtras> {
    let guests = (before.guests != after.guests).then(|| emails(&after.guests));
    let video_call = (before.video_call != after.video_call).then_some(after.video_call);
    (guests.is_some() || video_call.is_some()).then_some(ChangeExtras { guests, video_call })
}

fn emails(guests: &[String]) -> Vec<Email> {
    guests.iter().cloned().map(Email).collect()
}

fn new_event_id() -> EventId {
    EventId(Uuid::now_v7())
}
