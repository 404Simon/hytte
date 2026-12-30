import type { Schemas } from "../api/client";
import type { CalendarId } from "../api/schema";
import type { Occurrence } from "../calendar/occurrences";
import { addDays, type Day } from "../time/days";
import {
  addMilliseconds,
  atTime,
  dayOf,
  millisecondsBetween,
  minuteOf,
  type Moment,
  ownZone,
  timeOf,
} from "../time/moments";
import type { ImportedEvent, SeenOccurrence, When } from "../wasm/hytte_wasm";

export interface Draft {
  title: string;
  calendarId: CalendarId;
  allDay: boolean;
  start: Moment;
  end: Moment;
  repeat: Schemas["Repeat"] | null;
  location: string;
  description: string;
  audience: Schemas["Audience"];
  guests: string[];
  newGuest: string;
  videoCall: boolean;
}

const HOUR = 3_600_000;
const LATEST_START = 22;

export function nextHour(day: Day, now: Moment): Moment {
  const hour = Math.min(Math.floor(minuteOf(now) / 60) + 1, LATEST_START);
  return atTime(day, `${String(hour).padStart(2, "0")}:00`);
}

export function newDraft(start: Moment, allDay: boolean, calendarId: CalendarId): Draft {
  return {
    title: "",
    calendarId,
    allDay,
    start,
    end: addMilliseconds(start, HOUR),
    repeat: null,
    location: "",
    description: "",
    audience: { kind: "everyone" },
    guests: [],
    newGuest: "",
    videoCall: false,
  };
}

export function importedDraft(event: ImportedEvent, calendarId: CalendarId): Draft {
  const { title, location, description, repeat, seen } = event;
  const times = timesOf(seen);
  const draft = newDraft(times.start, times.allDay, calendarId);
  return { ...draft, ...times, title, location, description, repeat };
}

function timesOf({ allDay, firstDay, lastDay, start, end }: SeenOccurrence) {
  if (!allDay) return { allDay, start, end };
  return { allDay, start: atTime(firstDay, "09:00"), end: atTime(lastDay, "10:00") };
}

export function draftOf(occurrence: Occurrence): Draft {
  const { event, date, calendar, title, location, description } = occurrence;
  const changes = event.exceptions.find((exception) => exception.date === date)?.changes;
  const extras = event.extras.find((given) => given.date == null);
  return {
    title,
    calendarId: calendar.id,
    ...timesOf(occurrence),
    repeat: event.schedule.repeat ?? null,
    location,
    description,
    audience: changes?.audience ?? event.audience,
    guests: extras?.guests.map(({ email }) => email) ?? [],
    newGuest: "",
    videoCall:
      extras?.callRequested === true || extras?.calls.some(({ kind }) => kind === "video") === true,
  };
}

export function addGuest(draft: Draft): Draft {
  const added = draft.newGuest.trim().toLowerCase();
  const known = added === "" || draft.guests.includes(added);
  return { ...draft, guests: known ? draft.guests : [...draft.guests, added], newGuest: "" };
}

export function moveTo(draft: Draft, start: Moment): Draft {
  const length = millisecondsBetween(draft.start, draft.end);
  return { ...draft, start, end: addMilliseconds(start, length) };
}

export function follow(draft: Draft, when: When): Draft {
  if (when.kind === "day") return moveTo(draft, atTime(when.day, timeOf(draft.start)));
  return { ...draft, allDay: false, start: when.start, end: when.end };
}

export function spanOf({ allDay, start, end }: Draft): Schemas["Span"] {
  if (allDay) return { kind: "allDay", start: dayOf(start), end: addDays(dayOf(end), 1) };
  const zone = ownZone();
  return { kind: "timed", start: { local: start, zone }, end: { local: end, zone } };
}

export function differs(a: unknown, b: unknown): boolean {
  return JSON.stringify(a) !== JSON.stringify(b);
}
