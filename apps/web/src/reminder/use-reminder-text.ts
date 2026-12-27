import { fill, useLanguage, useTexts } from "../texts";
import { useFormat } from "../time/format";
import { momentAt } from "../time/moments";

const MINUTE = 60_000;
const DAY = 24 * 60;
const UNITS = [
  ["day", DAY],
  ["hour", 60],
] as const;

export function useReminderText(): (minutes: number, allDay: boolean) => string {
  const language = useLanguage();
  const { reminders: texts } = useTexts();
  const { time } = useFormat();

  function length(count: number, unit: string) {
    return new Intl.NumberFormat(language, { style: "unit", unit, unitDisplay: "long" }).format(
      count,
    );
  }

  function beforeStart(minutes: number) {
    if (minutes === 0) return texts.atStart;
    const [unit, size] = UNITS.find((entry) => minutes % entry[1] === 0) ?? ["minute", 1];
    return fill(texts.before, { length: length(minutes / size, unit) });
  }

  function atTimeOfDay(minutes: number) {
    const days = Math.ceil(minutes / DAY);
    const at = { time: time(momentAt((days * DAY - minutes) * MINUTE)) };
    if (days <= 0) return fill(texts.sameDay, at);
    if (days === 1) return fill(texts.dayBefore, at);
    return fill(texts.daysBefore, { ...at, length: length(days, "day") });
  }

  return (minutes, allDay) => (allDay ? atTimeOfDay(minutes) : beforeStart(minutes));
}
