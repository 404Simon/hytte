use hytte_client::OccurrenceId;
use hytte_client::core::{Date, Zone};
use hytte_client::types::{
    Answer, CalendarNews, EventDetails, EventId, EventNews, News, NewsContent,
};

use crate::phrases::Phrases;
use crate::texts::fill;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewsText {
    pub title: String,
    pub detail: Option<String>,
    pub occurrence: Option<OccurrenceId>,
}

impl Phrases {
    #[must_use]
    pub fn news(&self, news: &News, today: Date, zone: &Zone) -> NewsText {
        let texts = &self.texts.inbox;
        let name = news.caused_by.as_ref().map_or(texts.someone, |name| name);
        let occurrence_on = |date| OccurrenceId {
            event: EventId(news.item_id),
            date,
        };
        match &news.content {
            NewsContent::Calendar(CalendarNews::Calendar {
                deleted,
                name: title,
            }) => {
                let text = if *deleted {
                    texts.calendar_deleted
                } else {
                    texts.calendar_restored
                };
                NewsText {
                    title: fill(text, &[("name", name), ("title", title)]),
                    detail: None,
                    occurrence: None,
                }
            }
            NewsContent::Event(content) => match &**content {
                EventNews::EventAnswered { answer, title } => {
                    let text = match answer {
                        Some(Answer::Yes) => texts.answered.yes,
                        Some(Answer::Maybe) => texts.answered.maybe,
                        Some(Answer::No) => texts.answered.no,
                        None => texts.answered.none,
                    };
                    NewsText {
                        title: fill(text, &[("name", name), ("title", title)]),
                        detail: None,
                        occurrence: news.date.map(occurrence_on),
                    }
                }
                EventNews::EventChanged {
                    before,
                    after,
                    title,
                } => {
                    let (text, detail) = self.change(before, after, today, zone);
                    let date = news
                        .date
                        .unwrap_or_else(|| after.schedule.next_occurrence(today).date);
                    NewsText {
                        title: fill(text, &[("name", name), ("title", title)]),
                        detail: Some(detail),
                        occurrence: (!after.cancelled).then(|| occurrence_on(date)),
                    }
                }
            },
        }
    }

    fn change(
        &self,
        before: &EventDetails,
        after: &EventDetails,
        today: Date,
        zone: &Zone,
    ) -> (&'static str, String) {
        let texts = &self.texts.inbox;
        let next_date = |details: &EventDetails| self.next_date(&details.schedule, today, zone);
        let from_to =
            |before: &str, after: &str| fill(texts.change, &[("before", before), ("after", after)]);
        if after.cancelled {
            (texts.cancelled, next_date(before))
        } else if before.cancelled {
            (texts.restored, next_date(after))
        } else if before.schedule != after.schedule {
            (texts.moved, from_to(&next_date(before), &next_date(after)))
        } else {
            let place = |details: &EventDetails| match details.location.as_str() {
                "" => texts.no_place.to_owned(),
                location => location.to_owned(),
            };
            (texts.relocated, from_to(&place(before), &place(after)))
        }
    }
}
