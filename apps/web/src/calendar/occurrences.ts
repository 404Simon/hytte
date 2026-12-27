import { useMemo } from "react";

import type { CalendarId } from "../api/schema";
import {
  type Calendar,
  type CalendarEvent,
  listedProjects,
  type Project,
  useCopy,
} from "../copy/copy";
import { type Texts, useTexts } from "../texts";
import type { Day } from "../time/days";
import { ownZone } from "../time/moments";
import { Repetition, type SeenOccurrence, type Wanted } from "../wasm/hytte_wasm";
import { useHiddenCalendars } from "./hidden-calendars";

export interface Source {
  event: CalendarEvent;
  project: Project;
  calendar: Calendar;
}

interface Wording {
  title: string;
  location: string;
  description: string;
}

export interface Occurrence extends SeenOccurrence, Source, Wording {
  id: string;
  seen: SeenOccurrence;
}

type Placeholders = Pick<Texts["calendar"], "busy" | "untitled">;

const repetitions = new WeakMap<CalendarEvent, Repetition>();

export function useOccurrences(from: Day, to: Day): Occurrence[] {
  const { projects, sidebar } = useCopy();
  const { hidden } = useHiddenCalendars();
  const texts = useTexts().calendar;
  return useMemo(() => {
    const zone = ownZone();
    const listed = listedProjects({ projects, sidebar });
    const shown = shownCalendars(listed, ({ id }) => !hidden.includes(id));
    return listed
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
  }, [projects, sidebar, hidden, from, to, texts]);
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

export function shownCalendars(
  projects: Project[],
  isShown: (calendar: Calendar) => boolean,
): ReadonlyMap<CalendarId, Calendar> {
  const bySource = new Map<string, Calendar>();
  const mostDetailedLast = projects
    .flatMap(({ kind, calendars }) =>
      calendars.map((calendar) => ({ calendar, detail: detailOf(calendar, kind) })),
    )
    .toSorted((a, b) => a.detail - b.detail);
  for (const { calendar } of mostDetailedLast) {
    if (!isShown(calendar)) continue;
    bySource.set(calendar.subscription?.id ?? calendar.id, calendar);
  }
  return new Map([...bySource.values()].map((calendar) => [calendar.id, calendar]));
}

export function shownEvents(
  project: Project,
  calendars: ReadonlyMap<CalendarId, Calendar>,
): Source[] {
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

export function closestOccurrence(
  source: Source,
  wanted: Omit<Wanted, "zone">,
  texts: Placeholders,
): Occurrence | undefined {
  const seen = repetitionOf(source.event).closest({ ...wanted, zone: ownZone() });
  return seen && describe(source, seen, texts);
}

export function occurrenceId(event: string, date: Day): string {
  return `${event}_${date}`;
}

export function isSameSeries({ event }: Occurrence, openEvent: string | undefined): boolean {
  return openEvent !== undefined && openEvent.split("_")[0] === event.id;
}

function describe(source: Source, seen: SeenOccurrence, texts: Placeholders): Occurrence {
  const { event } = source;
  const wording = wordingOf(event, seen.date);
  return {
    ...seen,
    ...source,
    seen,
    id: occurrenceId(event.id, seen.date),
    ...wording,
    title: wording.title || (event.locked ? texts.busy : texts.untitled),
  };
}

export function wordingOf(event: CalendarEvent, date: Day | null): Wording {
  const changes = event.exceptions.find((exception) => exception.date === date)?.changes;
  return {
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

export function takesEvents({ role }: Project, { subscription }: Calendar): boolean {
  return role !== "viewer" && (subscription == null || subscription.access === "edit");
}

export function isEditable({ project, calendar, event }: Source): boolean {
  return takesEvents(project, calendar) && !event.locked;
}
