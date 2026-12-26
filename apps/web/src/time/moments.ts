import type { Moment } from "../api/schema";
import { asDay, type Day, isDay } from "./days";

export type { Moment };

function isMoment(value: string): value is Moment {
  return isDay(value.slice(0, 10)) && /^T([01]\d|2[0-3])(:[0-5]\d){2}$/.test(value.slice(10));
}

export function asMoment(value: string): Moment {
  if (!isMoment(value)) throw new RangeError(`${value} is not a moment`);
  return value;
}

export function momentAt(time: number): Moment {
  return asMoment(new Date(time).toISOString().slice(0, 19));
}

export function dayOf(moment: Moment): Day {
  return asDay(moment.slice(0, 10));
}

export function minuteOf(moment: Moment): number {
  return Number(moment.slice(11, 13)) * 60 + Number(moment.slice(14, 16));
}
