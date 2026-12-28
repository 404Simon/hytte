use hytte_client::Occurrence;
use hytte_client::types::{Answer, Guest, Member};

use crate::phrases::Phrases;
use crate::texts::fill;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub answer: Option<Answer>,
    pub notes: String,
}

impl Phrases {
    #[must_use]
    pub fn people(&self, occurrence: &Occurrence, members: &[Member]) -> Vec<Person> {
        let asked = if members.len() > 1 {
            occurrence.asked_members(members)
        } else {
            Vec::new()
        };
        let members = asked.into_iter().map(|member| Person {
            name: member.name.to_string(),
            answer: occurrence.answer_of(member.id),
            notes: String::new(),
        });
        let guests = occurrence.extras().map_or(&[][..], |extras| &extras.guests);
        let guests = guests.iter().map(|guest| Person {
            name: guest.name.as_ref().unwrap_or(&guest.email).clone(),
            answer: guest.answer,
            notes: self.guest_notes(guest),
        });
        members.chain(guests).collect()
    }

    fn guest_notes(&self, guest: &Guest) -> String {
        let texts = &self.texts.event;
        let count = guest.companions.to_string();
        let companions = fill(texts.companions, &[("count", &count)]);
        let notes = [
            guest.optional.then_some(texts.optional),
            (guest.companions > 0).then_some(&*companions),
            Some(&*guest.comment).filter(|comment| !comment.is_empty()),
        ];
        notes.into_iter().flatten().collect::<Vec<_>>().join(" · ")
    }
}
