import { type Language, useLanguage, useTexts } from "../texts";
import { useToday } from "./clock";
import { addDays, type Day } from "./days";
import type { Moment } from "./moments";

const FALLBACK: Record<Language, string> = { de: "de-DE", en: "en-GB" };

const FORMATS = {
  month: { month: "long" },
  weekday: { weekday: "long" },
  shortWeekday: { weekday: "short" },
  letter: { weekday: "narrow" },
  shortDay: { day: "numeric", month: "short" },
  shortDate: { day: "numeric", month: "short", year: "numeric" },
  longDate: { day: "numeric", month: "long", year: "numeric" },
  longDay: { weekday: "long", day: "numeric", month: "long" },
  time: { hour: "2-digit", minute: "2-digit" },
} satisfies Record<string, Intl.DateTimeFormatOptions>;

const HOUR = { hour: "numeric" } satisfies Intl.DateTimeFormatOptions;

type Format = (at: Day | Moment) => string;
type Formats = Record<keyof typeof FORMATS | "hour", Format>;

const created = new Map<Language, Formats>();

export function useFormat(): Formats {
  const language = useLanguage();
  const formats = created.get(language) ?? createFormats(language);
  created.set(language, formats);
  return formats;
}

function createFormats(language: Language): Formats {
  const locale =
    navigator.languages.find((tag) => tag.startsWith(`${language}-`)) ?? FALLBACK[language];
  const { hour12 } = new Intl.DateTimeFormat(locale, HOUR).resolvedOptions();
  const format = (options: Intl.DateTimeFormatOptions): Format => {
    const formatter = new Intl.DateTimeFormat(locale, { ...options, timeZone: "UTC" });
    return (at) => formatter.format(new Date(at.includes("T") ? `${at}Z` : at));
  };
  return {
    month: format(FORMATS.month),
    weekday: format(FORMATS.weekday),
    shortWeekday: format(FORMATS.shortWeekday),
    letter: format(FORMATS.letter),
    shortDay: format(FORMATS.shortDay),
    shortDate: format(FORMATS.shortDate),
    longDate: format(FORMATS.longDate),
    longDay: format(FORMATS.longDay),
    time: format(FORMATS.time),
    hour: format(hour12 === true ? HOUR : FORMATS.time),
  };
}

export function useDayName(): (day: Day) => string {
  const { calendar } = useTexts();
  const today = useToday();
  const { weekday } = useFormat();
  return (day) => {
    if (day === today) return calendar.today;
    if (day === addDays(today, 1)) return calendar.tomorrow;
    return weekday(day);
  };
}
