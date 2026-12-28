use hytte_api::{Answer, Audience, Reminders, UserId};
use hytte_core::{InvalidRange, Range, Zone};
use jiff::{SignedDuration, Timestamp, ToSpan};

use crate::copy::LocalCopy;
use crate::occurrence::{Occurrence, Source, shown_calendars, shown_events};

const DAYS_BEFORE: i32 = 4 * 7;
const MARGIN_DAYS: i32 = 2;

const HOUR: i32 = 60;
const DAY: i32 = 24 * HOUR;
const TIMED: [i32; 5] = [0, 10, 30, HOUR, DAY];
const ALL_DAY: [i32; 3] = [-9 * HOUR, 6 * HOUR, 6 * DAY + 15 * HOUR];

#[must_use]
pub const fn usual_reminders(all_day: bool) -> &'static [i32] {
    if all_day { &ALL_DAY } else { &TIMED }
}

#[derive(Clone, Debug)]
pub struct DueReminder {
    pub time: Timestamp,
    pub start: Timestamp,
    pub occurrence: Occurrence,
}

impl Source {
    #[must_use]
    pub fn reminders(&self) -> &Reminders {
        let defaults = &self.calendar.preferences.reminders;
        let usual = if self.event.is_all_day() {
            &defaults.all_day
        } else {
            &defaults.timed
        };
        self.event.data.reminders.as_ref().unwrap_or(usual)
    }

    fn reminds(&self, occurrence: &Occurrence, user: UserId) -> bool {
        let date = Some(occurrence.seen.date);
        let is_asked = match self.event.audience(date) {
            Audience::Everyone => true,
            Audience::Chosen(members) => members.contains(&user),
        };
        (is_asked || self.event.data.reminders.is_some())
            && self.event.answer_of(user, date) != Some(Answer::No)
    }
}

impl LocalCopy {
    pub fn due_reminders(
        &self,
        user: UserId,
        zone: &Zone,
        after: Timestamp,
        until: Timestamp,
    ) -> Result<Vec<DueReminder>, InvalidRange> {
        let [first, last] = [after, until].map(|time| zone.local(time).date());
        let range = Range::new(
            first - MARGIN_DAYS.days(),
            last + (DAYS_BEFORE + MARGIN_DAYS).days(),
            zone.clone(),
        )?;
        let calendars = shown_calendars(&self.projects, |_| true);
        let sources = self
            .projects
            .iter()
            .flat_map(|project| shown_events(project, &calendars))
            .filter(|source| !source.reminders().is_empty());
        let mut due = Vec::new();
        for source in sources {
            let event = &source.event;
            for occurrence in event.data.schedule.occurrences(&range, &event.exceptions) {
                let start = occurrence.span.starts_at(zone);
                let occurrence = Occurrence::new(source.clone(), occurrence.seen_from(zone));
                if !source.reminds(&occurrence, user) {
                    continue;
                }
                due.extend(
                    source
                        .reminders()
                        .iter()
                        .map(|minutes| start - SignedDuration::from_mins(i64::from(*minutes)))
                        .filter(|time| after < *time && *time <= until)
                        .map(|time| DueReminder {
                            time,
                            start,
                            occurrence: occurrence.clone(),
                        }),
                );
            }
        }
        due.sort_by_key(|reminder| (reminder.time, reminder.start));
        Ok(due)
    }
}
