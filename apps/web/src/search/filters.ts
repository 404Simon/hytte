import type { CalendarId } from "../api/schema";
import type { Answer } from "../event/people";
import type { Day } from "../time/days";

export interface Filters {
  calendars: CalendarId[];
  from: Day | null;
  to: Day | null;
  email: string | null;
  answer: Answer | "none" | "any";
  repetition: "any" | "repeating" | "single";
}

export const NO_FILTERS: Filters = {
  calendars: [],
  from: null,
  to: null,
  email: null,
  answer: "any",
  repetition: "any",
};

export function countFilters(filters: Filters): number {
  const { calendars, from, to, email, answer, repetition } = filters;
  return [
    calendars.length > 0,
    from !== null || to !== null,
    email !== null,
    answer !== "any",
    repetition !== "any",
  ].filter(Boolean).length;
}
