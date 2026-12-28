use std::collections::{BTreeMap, BTreeSet, HashMap};

use hytte_api::{Access, Answer, Audience, Email, Member, ProjectId, UserId};
use hytte_core::Date;

use crate::copy::{Event, LocalCopy};
use crate::occurrence::{Occurrence, Source};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownPerson {
    pub email: String,
    pub name: String,
}

impl Event {
    #[must_use]
    pub fn audience(&self, date: Option<Date>) -> &Audience {
        let mut exceptions = self.data.exceptions.iter();
        exceptions
            .find(|exception| Some(exception.date) == date)
            .and_then(|exception| exception.changes.audience.as_ref())
            .unwrap_or(&self.data.audience)
    }

    #[must_use]
    pub fn answer_of(&self, user: UserId, date: Option<Date>) -> Option<Answer> {
        let given_for = |date| {
            let mut answers = self.data.answers.iter();
            answers.find(|answer| answer.user_id == user && answer.date == date)
        };
        given_for(date)
            .or_else(|| given_for(None))
            .map(|given| given.answer)
    }
}

impl Source {
    #[must_use]
    pub fn asked_members<'a>(&self, members: &'a [Member], date: Option<Date>) -> Vec<&'a Member> {
        let subscription = self.calendar.subscription.as_ref();
        let shared_fully =
            subscription.is_none_or(|subscription| subscription.access == Access::Edit);
        let asks = matches!(self.event.data.audience, Audience::Chosen(_))
            || (members.len() > 1 && shared_fully);
        if !asks {
            return Vec::new();
        }
        match self.event.audience(date) {
            Audience::Everyone => members.iter().collect(),
            Audience::Chosen(chosen) => members
                .iter()
                .filter(|member| chosen.contains(&member.id))
                .collect(),
        }
    }

    pub(crate) fn answers_by_email(
        &self,
        members: &[Member],
        date: Option<Date>,
    ) -> BTreeMap<String, Option<Answer>> {
        let guests = self
            .event
            .extras(date)
            .map_or(&[][..], |extras| &extras.guests);
        let asked = self.asked_members(members, date);
        guests
            .iter()
            .map(|guest| (guest.email.clone(), guest.answer))
            .chain(asked.into_iter().map(|member| {
                let answer = self.event.answer_of(member.id, date);
                (member.email.to_string(), answer)
            }))
            .collect()
    }
}

impl Occurrence {
    #[must_use]
    pub fn asked_members<'a>(&self, members: &'a [Member]) -> Vec<&'a Member> {
        self.source.asked_members(members, Some(self.seen.date))
    }

    #[must_use]
    pub fn answer_of(&self, user: UserId) -> Option<Answer> {
        self.source.event.answer_of(user, Some(self.seen.date))
    }

    #[must_use]
    pub fn answered_date(&self) -> Option<Date> {
        self.source.event.repeats().then_some(self.seen.date)
    }
}

impl LocalCopy {
    #[must_use]
    pub fn known_guests(&self) -> BTreeSet<Email> {
        self.projects
            .iter()
            .flat_map(|project| &project.events)
            .flat_map(|event| &event.data.extras)
            .flat_map(|extras| &extras.guests)
            .map(|guest| Email(guest.email.clone()))
            .collect()
    }

    #[must_use]
    pub fn known_people(&self, members: &HashMap<ProjectId, Vec<Member>>) -> Vec<KnownPerson> {
        let guests = self.known_guests().into_iter();
        let guests = guests.map(|email| (email.to_string(), email.to_string()));
        let members = members.values().flatten().map(|member| {
            let name = format!("{} ({})", *member.name, *member.email);
            (member.email.to_string(), name)
        });
        let people: BTreeMap<_, _> = guests.chain(members).collect();
        let people = people.into_iter();
        let mut people: Vec<_> = people
            .map(|(email, name)| KnownPerson { email, name })
            .collect();
        people.sort_by_cached_key(|person| person.name.to_lowercase());
        people
    }
}
