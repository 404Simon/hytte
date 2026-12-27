import {
  closestOccurrence,
  type Occurrence,
  occurrenceOn,
  shownCalendars,
  shownEvents,
  type Source,
  wordingOf,
} from "../calendar/occurrences";
import type { ProjectId } from "../api/schema";
import type { CalendarEvent, Project } from "../copy/copy";
import { answersByEmail } from "../event/people";
import type { Member } from "../project/members";
import type { Texts } from "../texts";
import { type Day, isDay } from "../time/days";
import type { Moment } from "../time/moments";
import { TextIndex } from "../wasm/hytte_wasm";
import type { Filters } from "./filters";

type WantedDate = Parameters<typeof closestOccurrence>[1];

interface Entry {
  source: Source;
  date: Day | null;
}

interface Search {
  text: string;
  filters: Filters;
  ownEmail: string | undefined;
  members: ReadonlyMap<ProjectId, Member[]>;
  now: Moment;
}

export interface Found {
  upcoming: Occurrence[];
  past: Occurrence[];
}

export function createSearch(
  projects: Project[],
  nameOf: (project: Project) => string,
  texts: Texts["calendar"],
): (search: Search) => Found {
  const entries = projects.flatMap((project) =>
    shownEvents(
      project,
      new Map(project.calendars.map((calendar) => [calendar.id, calendar])),
    ).flatMap((source) => [null, ...ownDates(source.event)].map((date) => ({ source, date }))),
  );
  const index = new TextIndex(
    entries.map(({ source: { event, calendar, project }, date }) => {
      const { title, location, description } = wordingOf(event, date);
      return [title, location, description, calendar.name, nameOf(project)].join("\n");
    }),
  );
  const known = new Map<string, Occurrence | undefined>();

  function closestOf(source: Source, wanted: WantedDate): Occurrence | undefined {
    const key = JSON.stringify([source.calendar.id, source.event.id, wanted]);
    if (!known.has(key)) known.set(key, closestOccurrence(source, wanted, texts));
    return known.get(key);
  }

  function occurrencesOf(matches: Entry[], { filters: { from, to }, now }: Search): Occurrence[] {
    const series = matches.find(({ date }) => date === null);
    if (series !== undefined) {
      const except = otherDates(series.source, matches);
      const closest = closestOf(series.source, { from, to, except, now });
      return closest === undefined ? [] : [closest];
    }
    return matches
      .map(({ source, date }) => (date === null ? undefined : occurrenceOn(source, date, texts)))
      .filter((occurrence) => occurrence !== undefined)
      .filter(
        ({ firstDay, lastDay }) =>
          (from === null || lastDay >= from) && (to === null || firstDay <= to),
      );
  }

  return (search) => {
    const { text, filters, now } = search;
    const { calendars } = filters;
    const matching = new Set(index.find(text));
    const shown = shownCalendars(
      projects,
      ({ id }) => calendars.length === 0 || calendars.includes(id),
    );
    const found = entries.filter(
      (entry, position) =>
        matching.has(position) && shown.has(entry.source.calendar.id) && passes(entry, search),
    );
    const byStart = [...Map.groupBy(found, ({ source }) => source).values()]
      .flatMap((matches) => occurrencesOf(matches, search))
      .toSorted((a, b) => a.start.localeCompare(b.start));
    const { upcoming = [], past = [] } = Object.groupBy(byStart, ({ end }) =>
      end > now ? "upcoming" : "past",
    );
    return { upcoming, past: past.toReversed() };
  };
}

function otherDates({ event }: Source, matches: Entry[]): Day[] {
  const matching = new Set(matches.map(({ date }) => date));
  return ownDates(event).filter((date) => !matching.has(date));
}

function ownDates({ exceptions, answers, extras }: CalendarEvent): Day[] {
  const dates = [...exceptions, ...answers, ...extras].map(({ date }) => date);
  return [...new Set(dates.filter(isDay))];
}

function passes({ source, date }: Entry, { filters, ownEmail, members }: Search): boolean {
  const { email, answer, repetition } = filters;
  const repeating = source.event.schedule.repeat != null;
  if (repetition !== "any" && repeating !== (repetition === "repeating")) return false;
  if (email === null && answer === "any") return true;
  const answers = answersByEmail(members.get(source.project.id) ?? [], { ...source, date });
  return (
    (email === null || answers.has(email)) &&
    (answer === "any" || (ownEmail !== undefined && answers.get(ownEmail) === answer))
  );
}
