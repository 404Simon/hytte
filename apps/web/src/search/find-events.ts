import {
  closestOccurrence,
  type Occurrence,
  occurrenceOn,
  shownCalendars,
  shownEvents,
  type Source,
  wordingOf,
} from "../calendar/occurrences";
import type { CalendarEvent, Project } from "../copy/copy";
import type { Texts } from "../texts";
import type { Day } from "../time/days";
import type { Moment } from "../time/moments";
import { TextIndex } from "../wasm/hytte_wasm";

type WantedDate = Parameters<typeof closestOccurrence>[1];

interface Entry {
  source: Source;
  date: Day | null;
}

interface Search {
  text: string;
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
  const shown = shownCalendars(projects, () => true);

  const known = new Map<string, Occurrence | undefined>();

  function closestOf(source: Source, wanted: WantedDate): Occurrence | undefined {
    const key = JSON.stringify([source.calendar.id, source.event.id, wanted]);
    if (!known.has(key)) known.set(key, closestOccurrence(source, wanted, texts));
    return known.get(key);
  }

  function occurrencesOf(matches: Entry[], now: Moment): Occurrence[] {
    const series = matches.find(({ date }) => date === null);
    const occurrences =
      series === undefined
        ? matches.map(({ source, date }) =>
            date === null ? null : occurrenceOn(source, date, texts),
          )
        : [
            closestOf(series.source, {
              from: null,
              to: null,
              except: otherDates(series.source, matches),
              now,
            }),
          ];
    return occurrences.filter((occurrence) => occurrence != null);
  }

  return ({ text, now }) => {
    const matching = new Set(index.find(text));
    const found = entries.filter(
      ({ source }, position) => matching.has(position) && shown.has(source.calendar.id),
    );
    const byStart = [...Map.groupBy(found, ({ source }) => source).values()]
      .flatMap((matches) => occurrencesOf(matches, now))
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

function ownDates({ exceptions }: CalendarEvent): Day[] {
  return exceptions.map(({ date }) => date);
}
