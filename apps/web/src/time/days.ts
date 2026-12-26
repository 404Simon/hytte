import type { Day } from "../api/schema";

export type { Day };

const LENGTH = 86_400_000;
export const WEEK = [0, 1, 2, 3, 4, 5, 6];

export function isDay(value: unknown): value is Day {
  if (typeof value !== "string" || !/^\d{4}-\d\d-\d\d$/.test(value)) return false;
  const time = Date.parse(value);
  return !Number.isNaN(time) && isoDay(time) === value;
}

export function asDay(value: string): Day {
  if (!isDay(value)) throw new RangeError(`${value} is not a day`);
  return value;
}

function isoDay(time: number): string {
  return new Date(time).toISOString().slice(0, 10);
}

export function addDays(day: Day, count: number): Day {
  return asDay(isoDay(Date.parse(day) + count * LENGTH));
}

function daysBetween(from: Day, to: Day): number {
  return Math.round((Date.parse(to) - Date.parse(from)) / LENGTH);
}

export function weekdayOf(day: Day): number {
  return (new Date(day).getUTCDay() + 6) % 7;
}

export function dayOfMonth(day: Day): number {
  return new Date(day).getUTCDate();
}

export function weekNumber(day: Day): number {
  const thursday = addDays(startOfWeek(day), 3);
  return Math.floor(daysBetween(startOfYear(thursday), thursday) / 7) + 1;
}

export function monthOf(day: Day): number {
  return new Date(day).getUTCMonth();
}

export function yearOf(day: Day): number {
  return new Date(day).getUTCFullYear();
}

export function startOfWeek(day: Day): Day {
  return addDays(day, -weekdayOf(day));
}

export function weekFrom(monday: Day): Day[] {
  return WEEK.map((weekday) => addDays(monday, weekday));
}

function startOfYear(day: Day): Day {
  return addMonths(day, -monthOf(day));
}

export function startOfMonth(day: Day): Day {
  return addMonths(day, 0);
}

export function addMonths(day: Day, count: number): Day {
  return asDay(isoDay(Date.UTC(yearOf(day), monthOf(day) + count)));
}

export function isSameMonth(a: Day, b: Day): boolean {
  return startOfMonth(a) === startOfMonth(b);
}

export function weeksOfMonth(day: Day): Day[] {
  const first = startOfWeek(startOfMonth(day));
  const count = Math.ceil(daysBetween(first, addMonths(day, 1)) / 7);
  return Array.from({ length: count }, (_, week) => addDays(first, week * 7));
}
