import { useMemo } from "react";

import type { CalendarId } from "../api/schema";
import { type Calendar, type CalendarEvent, type Project, useCopy } from "../copy/copy";
import type { Day } from "../time/days";
import { ownZone } from "../time/moments";
import { Repetition, type SeenOccurrence } from "../wasm/hytte_wasm";
import { useHiddenCalendars } from "./hidden-calendars";

interface Source {
  event: CalendarEvent;
  project: Project;
  calendar: Calendar;
}

export interface Occurrence extends SeenOccurrence, Source {
  id: string;
  seen: SeenOccurrence;
  title: string;
  location: string;
  description: string;
}

const repetitions = new WeakMap<CalendarEvent, Repetition>();

export function useOccurrences(from: Day, to: Day): Occurrence[] {
  const projects = useCopy((copy) => copy.projects);
  const { hidden } = useHiddenCalendars();
  return useMemo(() => {
    const zone = ownZone();
    return projects
      .flatMap((project) => visibleEvents(project, hidden))
      .flatMap((source) =>
        repetitionOf(source.event)
          .occurrences(from, to, zone)
          .map((seen) => describe(source, seen)),
      )
      .toSorted(
        (a, b) =>
          Number(b.ribbon) - Number(a.ribbon) ||
          a.start.localeCompare(b.start) ||
          a.title.localeCompare(b.title),
      );
  }, [projects, hidden, from, to]);
}

export function isOn(day: Day, { firstDay, lastDay }: Occurrence): boolean {
  return firstDay <= day && day <= lastDay;
}

export function arrange<T extends { index: number }>(
  occurrences: Occurrence[],
  place: (seen: SeenOccurrence[]) => T[],
) {
  return place(occurrences.map(({ seen }) => seen)).flatMap((placed) => {
    const occurrence = occurrences[placed.index];
    return occurrence === undefined ? [] : [{ ...placed, occurrence }];
  });
}

function visibleEvents(project: Project, hidden: CalendarId[]): Source[] {
  const { calendars, events } = project;
  const visible = new Map(
    calendars.filter(({ id }) => !hidden.includes(id)).map((calendar) => [calendar.id, calendar]),
  );
  return events.flatMap((event) => {
    const calendar = visible.get(event.calendarId);
    return calendar === undefined ? [] : [{ event, project, calendar }];
  });
}

export function occurrenceOn(source: Source, date: Day): Occurrence | undefined {
  const seen = repetitionOf(source.event).occurrenceOn(date, ownZone());
  return seen && describe(source, seen);
}

export function occurrenceId(event: string, date: Day): string {
  return `${event}_${date}`;
}

function describe(source: Source, seen: SeenOccurrence): Occurrence {
  const { event } = source;
  const changes = event.exceptions.find(({ date }) => date === seen.date)?.changes;
  return {
    ...seen,
    ...source,
    seen,
    id: occurrenceId(event.id, seen.date),
    title: changes?.title ?? event.title,
    location: changes?.location ?? event.location,
    description: changes?.description ?? event.description,
  };
}

function repetitionOf(event: CalendarEvent): Repetition {
  const known = repetitions.get(event);
  if (known !== undefined) return known;
  const repetition = new Repetition(event);
  repetitions.set(event, repetition);
  return repetition;
}
