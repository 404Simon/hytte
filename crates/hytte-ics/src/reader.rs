use std::collections::BTreeMap;

use calcard::common::PartialDateTime;
use calcard::icalendar::timezone::TzResolver;
use calcard::icalendar::{
    ICalendar, ICalendarComponent, ICalendarComponentType, ICalendarDuration, ICalendarEntry,
    ICalendarProperty, ICalendarRecurrenceRule, ICalendarStatus, ICalendarTransparency,
    ICalendarValue,
};
use hytte_core::{Date, Moment, Repeat, RepeatEnd, Schedule, Shape, Span, YEARS, Zone};
use jiff::SignedDuration;
use jiff::civil::{DateTime, Time};

use crate::{Details, Event, Exception, Key};

pub struct Reader<'a> {
    file: &'a ICalendar,
    zones: TzResolver<&'a str>,
    floating: &'a Zone,
    utc: Zone,
}

const MAX_SERIES: usize = 5000;

struct Unreadable;

enum Point {
    Day(Date),
    Time(Moment),
}

impl<'a> Reader<'a> {
    pub fn new(file: &'a ICalendar, floating: &'a Zone) -> Self {
        Self {
            file,
            zones: file.build_tz_resolver(),
            floating,
            utc: "UTC".parse().expect("UTC is a time zone"),
        }
    }

    pub fn read(&self) -> (Vec<Event>, usize) {
        let mut by_uid: BTreeMap<String, Vec<&ICalendarComponent>> = BTreeMap::new();
        let mut unreadable = 0;
        let mut series = 0;
        for component in &self.file.components {
            if component.component_type == ICalendarComponentType::VEvent {
                if component.has_property(&ICalendarProperty::Rrule) {
                    series += 1;
                    if series > MAX_SERIES {
                        unreadable += 1;
                        continue;
                    }
                }
                match self.uid(component) {
                    Ok(uid) => by_uid.entry(uid).or_default().push(component),
                    Err(Unreadable) => unreadable += 1,
                }
            }
        }
        let mut events = Vec::new();
        for (uid, components) in by_uid {
            for event in self.events(&uid, components) {
                match event {
                    Ok(event) => events.push(event),
                    Err(Unreadable) => unreadable += 1,
                }
            }
        }
        (events, unreadable)
    }

    fn uid(&self, component: &ICalendarComponent) -> Result<String, Unreadable> {
        if let Some(uid) = component.uid() {
            return Ok(uid.to_owned());
        }
        let start = self.span(component)?.starts_at(self.floating);
        Ok(format!("{start} {}", details(component).title))
    }

    fn events(
        &self,
        uid: &str,
        mut components: Vec<&ICalendarComponent>,
    ) -> Vec<Result<Event, Unreadable>> {
        components.sort_by_key(|component| sequence(component));
        let (occurrences, series): (Vec<_>, Vec<_>) = components
            .into_iter()
            .partition(|component| component.is_recurrence_override());
        let mut results = Vec::new();
        let mut series = match series.last() {
            Some(component) if is_cancelled(component) => return results,
            Some(component) => self
                .series(uid, component)
                .map_err(|unreadable| results.push(Err(unreadable)))
                .ok(),
            None => None,
        };
        let mut overrides = Vec::new();
        for component in occurrences {
            match self.occurrence(component, series.as_ref()) {
                Ok((date, exception)) => overrides.push((component, date, exception)),
                Err(unreadable) => results.push(Err(unreadable)),
            }
        }
        let dates = overrides.iter().map(|(_, date, _)| *date).collect();
        let repeated = series
            .as_ref()
            .map_or_default(|series| series.schedule.repeats_on_any(dates));
        let mut single = BTreeMap::new();
        for (component, date, exception) in overrides {
            match (&mut series, exception) {
                (Some(series), exception) if repeated.contains(&date) => {
                    series.exceptions.insert(date, exception);
                }
                (_, Exception::Cancelled) => {
                    single.remove(&date);
                }
                (_, Exception::Changed { details, span }) => {
                    let event = Event {
                        key: Key {
                            uid: uid.to_owned(),
                            occurrence: Some(date),
                        },
                        details,
                        busy: is_busy(component),
                        schedule: span.into(),
                        exceptions: BTreeMap::new(),
                    };
                    single.insert(date, event);
                }
            }
        }
        results.extend(series.into_iter().chain(single.into_values()).map(Ok));
        results
    }

    fn series(&self, uid: &str, component: &ICalendarComponent) -> Result<Event, Unreadable> {
        let span = self.span(component)?;
        let schedule = match component.property(&ICalendarProperty::Rrule) {
            None => span.into(),
            Some(entry) => {
                let Some(ICalendarValue::RecurrenceRule(rule)) = entry.values.first() else {
                    return Err(Unreadable);
                };
                let repeat = self.repeat(entry, rule, span.shape())?;
                Schedule::from_first_match(&span, repeat).map_err(|_| Unreadable)?
            }
        };
        let cancelled = component
            .properties(&ICalendarProperty::Exdate)
            .flat_map(|entry| entry.values.iter().map(move |value| (entry, value)))
            .map(|(entry, value)| self.date(entry, value, schedule.span().shape()))
            .collect::<Result<_, _>>()?;
        let exceptions = schedule
            .repeats_on_any(cancelled)
            .into_iter()
            .map(|date| (date, Exception::Cancelled))
            .collect();
        Ok(Event {
            key: Key {
                uid: uid.to_owned(),
                occurrence: None,
            },
            details: details(component),
            busy: is_busy(component),
            schedule,
            exceptions,
        })
    }

    fn occurrence(
        &self,
        component: &ICalendarComponent,
        series: Option<&Event>,
    ) -> Result<(Date, Exception), Unreadable> {
        let span = self.span(component)?;
        let original = series.map_or(&span, |series| series.schedule.span());
        let (entry, value) =
            first_value(component, &ICalendarProperty::RecurrenceId).ok_or(Unreadable)?;
        let date = self.date(entry, value, original.shape())?;
        let exception = if is_cancelled(component) {
            Exception::Cancelled
        } else {
            Exception::Changed {
                details: details(component),
                span,
            }
        };
        Ok((date, exception))
    }

    fn span(&self, component: &ICalendarComponent) -> Result<Span, Unreadable> {
        let point = |property| {
            first_value(component, property)
                .map(|(entry, value)| self.point(entry, partial(value)?, self.floating))
                .transpose()
        };
        let duration = match first_value(component, &ICalendarProperty::Duration) {
            Some((_, ICalendarValue::Duration(duration))) => Some(duration),
            _ => None,
        };
        let end = point(&ICalendarProperty::Dtend)?;
        let shape = match point(&ICalendarProperty::Dtstart)?.ok_or(Unreadable)? {
            Point::Day(start) => {
                let end = match (end, duration) {
                    (Some(Point::Day(end)), _) => end,
                    (Some(Point::Time(end)), _) => end.local.date(),
                    (None, Some(duration)) => start
                        .checked_add(SignedDuration::from_secs(duration.as_seconds()))
                        .map_err(|_| Unreadable)?,
                    (None, None) => start,
                };
                let next = start.tomorrow().map_err(|_| Unreadable)?;
                Shape::AllDay {
                    start,
                    end: end.max(next),
                }
            }
            Point::Time(start) => {
                let end = match (end, duration) {
                    (Some(Point::Time(end)), _) => end,
                    (Some(Point::Day(_)), _) => return Err(Unreadable),
                    (None, Some(duration)) => self.after(&start, duration)?,
                    (None, None) => start.clone(),
                };
                Shape::Timed { start, end }
            }
        };
        shape.try_into().map_err(|_| Unreadable)
    }

    fn after(&self, start: &Moment, duration: &ICalendarDuration) -> Result<Moment, Unreadable> {
        let days = 7 * i64::from(duration.weeks) + i64::from(duration.days);
        let days = SignedDuration::from_hours(24 * days);
        let rest = SignedDuration::from_secs(duration.as_seconds()) - days;
        let on_last_day = later(start.local, days, &start.zone)?;
        let end = later(on_last_day.seen_from(&self.utc), rest, &self.utc)?;
        Ok(Moment {
            local: end.seen_from(&start.zone),
            zone: start.zone.clone(),
        })
    }

    fn repeat(
        &self,
        entry: &ICalendarEntry,
        rule: &ICalendarRecurrenceRule,
        start: &Shape,
    ) -> Result<Repeat, Unreadable> {
        let end = match (rule.count, &rule.until) {
            (Some(count), _) => RepeatEnd::Count {
                count: count.try_into().map_err(|_| Unreadable)?,
            },
            (None, Some(until)) if is_after_supported_years(until) => RepeatEnd::Never,
            (None, Some(until)) => RepeatEnd::Until {
                date: self.last_date(entry, until, start)?,
            },
            (None, None) => RepeatEnd::Never,
        };
        let mut rule = rule.clone();
        rule.count = None;
        rule.until = None;
        for times in [&mut rule.byhour, &mut rule.byminute, &mut rule.bysecond] {
            if times.len() == 1 {
                times.clear();
            }
        }
        Ok(Repeat {
            rule: rule.to_string().parse().map_err(|_| Unreadable)?,
            end,
        })
    }

    fn last_date(
        &self,
        entry: &ICalendarEntry,
        until: &PartialDateTime,
        start: &Shape,
    ) -> Result<Date, Unreadable> {
        let Shape::Timed { start, .. } = start else {
            return day(until);
        };
        match self.point(entry, until, &start.zone)? {
            Point::Day(date) => Ok(date),
            Point::Time(until) => {
                let until = until.seen_from(&start.zone);
                if until.time() < start.local.time() {
                    until.date().yesterday().map_err(|_| Unreadable)
                } else {
                    Ok(until.date())
                }
            }
        }
    }

    fn date(
        &self,
        entry: &ICalendarEntry,
        value: &ICalendarValue,
        series: &Shape,
    ) -> Result<Date, Unreadable> {
        let value = partial(value)?;
        let Shape::Timed { start, .. } = series else {
            return day(value);
        };
        Ok(match self.point(entry, value, &start.zone)? {
            Point::Day(date) => date,
            Point::Time(moment) => moment.seen_from(&start.zone).date(),
        })
    }

    fn point(
        &self,
        entry: &ICalendarEntry,
        value: &PartialDateTime,
        floating: &Zone,
    ) -> Result<Point, Unreadable> {
        let date = day(value)?;
        let (Some(hour), Some(minute)) = (value.hour, value.minute) else {
            return Ok(Point::Day(date));
        };
        let second = value.second.unwrap_or(0).min(59);
        let [hour, minute, second] = [hour, minute, second].map(i8::try_from);
        let (Ok(hour), Ok(minute), Ok(second)) = (hour, minute, second) else {
            return Err(Unreadable);
        };
        let time = Time::new(hour, minute, second, 0).map_err(|_| Unreadable)?;
        let zone = if value.has_zone() {
            self.utc.clone()
        } else {
            entry
                .tz_id()
                .and_then(|id| self.zones.resolve(id)?.name()?.parse().ok())
                .unwrap_or_else(|| floating.clone())
        };
        Ok(Point::Time(Moment {
            local: date.to_datetime(time),
            zone,
        }))
    }
}

fn first_value<'a>(
    component: &'a ICalendarComponent,
    property: &ICalendarProperty,
) -> Option<(&'a ICalendarEntry, &'a ICalendarValue)> {
    let entry = component.property(property)?;
    Some((entry, entry.values.first()?))
}

fn partial(value: &ICalendarValue) -> Result<&PartialDateTime, Unreadable> {
    value.as_partial_date_time().ok_or(Unreadable)
}

fn day(value: &PartialDateTime) -> Result<Date, Unreadable> {
    let (Some(year), Some(month), Some(day)) = (value.year, value.month, value.day) else {
        return Err(Unreadable);
    };
    let (Ok(year), Ok(month), Ok(day)) = (year.try_into(), month.try_into(), day.try_into()) else {
        return Err(Unreadable);
    };
    Date::new(year, month, day)
        .ok()
        .filter(|date| YEARS.contains(&date.year()))
        .ok_or(Unreadable)
}

fn later(local: DateTime, duration: SignedDuration, zone: &Zone) -> Result<Moment, Unreadable> {
    let local = local
        .checked_add(duration)
        .ok()
        .filter(|local| YEARS.contains(&local.year()))
        .ok_or(Unreadable)?;
    Ok(Moment {
        local,
        zone: zone.clone(),
    })
}

fn is_after_supported_years(value: &PartialDateTime) -> bool {
    value
        .year
        .is_some_and(|year| i32::from(year) > i32::from(*YEARS.end()))
}

fn is_cancelled(component: &ICalendarComponent) -> bool {
    component.status() == Some(&ICalendarStatus::Cancelled)
}

fn is_busy(component: &ICalendarComponent) -> bool {
    component.transparency() != Some(&ICalendarTransparency::Transparent)
}

fn sequence(component: &ICalendarComponent) -> i64 {
    first_value(component, &ICalendarProperty::Sequence)
        .and_then(|(_, value)| value.as_integer())
        .unwrap_or(0)
}

fn details(component: &ICalendarComponent) -> Details {
    let text = |property| {
        first_value(component, property)
            .and_then(|(_, value)| value.as_text())
            .unwrap_or_default()
            .to_owned()
    };
    Details {
        title: text(&ICalendarProperty::Summary),
        description: text(&ICalendarProperty::Description),
        location: text(&ICalendarProperty::Location),
    }
}
