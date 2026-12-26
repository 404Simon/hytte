import { useMemo } from "react";

import { type Language, useLanguage, useTexts } from "../texts";
import { useToday } from "./clock";
import { addDays, type Day } from "./days";

const FALLBACK: Record<Language, string> = { de: "de-DE", en: "en-GB" };

const FORMATS = {
  month: { month: "long" },
  weekday: { weekday: "long" },
  shortWeekday: { weekday: "short" },
  letter: { weekday: "narrow" },
  shortDay: { day: "numeric", month: "short" },
  longDay: { weekday: "long", day: "numeric", month: "long" },
  time: { hour: "2-digit", minute: "2-digit" },
} satisfies Record<string, Intl.DateTimeFormatOptions>;

type Format = (moment: string) => string;

export function useFormat(): Record<keyof typeof FORMATS, Format> {
  const language = useLanguage();
  return useMemo(() => {
    const locale = navigator.languages.find((tag) => tag.startsWith(`${language}-`));
    const format = (options: Intl.DateTimeFormatOptions): Format => {
      const formatter = new Intl.DateTimeFormat(locale ?? FALLBACK[language], {
        ...options,
        timeZone: "UTC",
      });
      return (moment) => formatter.format(new Date(moment.includes("T") ? `${moment}Z` : moment));
    };
    return {
      month: format(FORMATS.month),
      weekday: format(FORMATS.weekday),
      shortWeekday: format(FORMATS.shortWeekday),
      letter: format(FORMATS.letter),
      shortDay: format(FORMATS.shortDay),
      longDay: format(FORMATS.longDay),
      time: format(FORMATS.time),
    };
  }, [language]);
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
