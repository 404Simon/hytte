import { useMemo } from "react";

import type { CalendarId } from "../api/schema";
import { type Calendar, type CalendarEvent, type Project, useCopy } from "../copy/copy";
import type { Day } from "../time/days";
import { Repetition, type SeenOccurrence } from "../wasm/hytte_wasm";
import { useHiddenCalendars } from "./hidden-calendars";

interface Source {
  event: CalendarEvent;
  calendar: Calendar;
}

export interface Occurrence extends SeenOccurrence, Source {
  id: string;
  title: string;
  location: string;
}

const repetitions = new WeakMap<CalendarEvent, Repetition>();

export function useOccurrences(from: Day, to: Day): Occurrence[] {
  const projects = useCopy((copy) => copy.projects);
  const { hidden } = useHiddenCalendars();
  return useMemo(
    () =>
      projects
        .flatMap((project) => visibleEvents(project, hidden))
        .flatMap((source) => occurrencesOf(source, from, to))
        .toSorted(
          (a, b) =>
            Number(b.ribbon) - Number(a.ribbon) ||
            a.start.localeCompare(b.start) ||
            a.title.localeCompare(b.title),
        ),
    [projects, hidden, from, to],
  );
}

export function isOn(day: Day, { firstDay, lastDay }: Occurrence): boolean {
  return firstDay <= day && day <= lastDay;
}

export function withOccurrences<T extends { index: number }>(
  places: T[],
  occurrences: Occurrence[],
) {
  return places.flatMap((place) => {
    const occurrence = occurrences[place.index];
    return occurrence === undefined ? [] : [{ ...place, occurrence }];
  });
}

function visibleEvents({ calendars, events }: Project, hidden: CalendarId[]): Source[] {
  const visible = new Map(
    calendars.filter(({ id }) => !hidden.includes(id)).map((calendar) => [calendar.id, calendar]),
  );
  return events.flatMap((event) => {
    const calendar = visible.get(event.calendarId);
    return calendar === undefined ? [] : [{ event, calendar }];
  });
}

function occurrencesOf({ event, calendar }: Source, from: Day, to: Day): Occurrence[] {
  const { timeZone } = new Intl.DateTimeFormat().resolvedOptions();
  return repetitionOf(event)
    .occurrences(from, to, timeZone)
    .map((seen) => {
      const changes = event.exceptions.find(({ date }) => date === seen.date)?.changes;
      return {
        ...seen,
        id: `${event.id} ${seen.date}`,
        event,
        calendar,
        title: changes?.title ?? event.title,
        location: changes?.location ?? event.location,
      };
    });
}

function repetitionOf(event: CalendarEvent): Repetition {
  const known = repetitions.get(event);
  if (known !== undefined) return known;
  const repetition = new Repetition(event);
  repetitions.set(event, repetition);
  return repetition;
}
