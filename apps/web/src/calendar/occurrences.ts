import { useMemo } from "react";

import type { CalendarId } from "../api/schema";
import { type Calendar, type CalendarEvent, type Project, useCopy } from "../copy/copy";
import { type Texts, useTexts } from "../texts";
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

type Placeholders = Pick<Texts["calendar"], "busy" | "untitled">;

const repetitions = new WeakMap<CalendarEvent, Repetition>();

export function useOccurrences(from: Day, to: Day): Occurrence[] {
  const projects = useCopy((copy) => copy.projects);
  const { hidden } = useHiddenCalendars();
  const texts = useTexts().calendar;
  return useMemo(() => {
    const zone = ownZone();
    const shown = shownCalendars(projects, hidden);
    return projects
      .flatMap((project) => shownEvents(project, shown))
      .flatMap((source) =>
        repetitionOf(source.event)
          .occurrences(from, to, zone)
          .map((seen) => describe(source, seen, texts)),
      )
      .toSorted(
        (a, b) =>
          Number(b.ribbon) - Number(a.ribbon) ||
          a.start.localeCompare(b.start) ||
          a.title.localeCompare(b.title),
      );
  }, [projects, hidden, from, to, texts]);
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

function shownCalendars(
  projects: Project[],
  hidden: CalendarId[],
): ReadonlyMap<CalendarId, Calendar> {
  const bySource = new Map<string, Calendar>();
  const mostDetailedLast = projects
    .flatMap(({ kind, calendars }) =>
      calendars.map((calendar) => ({ calendar, detail: detailOf(calendar, kind) })),
    )
    .toSorted((a, b) => a.detail - b.detail);
  for (const { calendar } of mostDetailedLast) {
    if (hidden.includes(calendar.id)) continue;
    bySource.set(calendar.subscription?.id ?? calendar.id, calendar);
  }
  return new Map([...bySource.values()].map((calendar) => [calendar.id, calendar]));
}

function shownEvents(project: Project, calendars: ReadonlyMap<CalendarId, Calendar>): Source[] {
  return project.events.flatMap((event) => {
    const calendar = calendars.get(event.calendarId);
    return calendar === undefined ? [] : [{ event, project, calendar }];
  });
}

function detailOf({ subscription }: Calendar, kind: Project["kind"]): number {
  if (subscription?.access === "busy") return 0;
  return kind === "personal" ? 2 : 1;
}

export function occurrenceOn(
  source: Source,
  date: Day,
  texts: Placeholders,
): Occurrence | undefined {
  const seen = repetitionOf(source.event).occurrenceOn(date, ownZone());
  return seen && describe(source, seen, texts);
}

export function occurrenceId(event: string, date: Day): string {
  return `${event}_${date}`;
}

function describe(source: Source, seen: SeenOccurrence, texts: Placeholders): Occurrence {
  const { event } = source;
  const changes = event.exceptions.find(({ date }) => date === seen.date)?.changes;
  return {
    ...seen,
    ...source,
    seen,
    id: occurrenceId(event.id, seen.date),
    title: (changes?.title ?? event.title) || (event.locked ? texts.busy : texts.untitled),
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

export function takesEvents({ role }: Project, { subscription }: Calendar): boolean {
  return role !== "viewer" && (subscription == null || subscription.access === "edit");
}

export function isEditable({ project, calendar, event }: Source): boolean {
  return takesEvents(project, calendar) && !event.locked;
}
