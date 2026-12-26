import { clsx } from "clsx";

import { useToday } from "../time/clock";
import {
  addDays,
  dayOfMonth,
  isSameMonth,
  startOfWeek,
  WEEK,
  weekFrom,
  weeksOfMonth,
} from "../time/days";
import { useFormat } from "../time/format";
import { useCalendar } from "./use-calendar";

export function MiniMonth() {
  const { letter, longDay } = useFormat();
  const { day, show } = useCalendar();
  const today = useToday();
  return (
    <div className="grid grid-cols-7 text-center text-xs font-semibold">
      {WEEK.map((weekday) => (
        <span key={weekday} className="py-1 text-faint">
          {letter(addDays(startOfWeek(today), weekday))}
        </span>
      ))}
      {weeksOfMonth(day)
        .flatMap(weekFrom)
        .map((date) => (
          <button
            key={date}
            type="button"
            aria-label={longDay(date)}
            onClick={() => show(date)}
            className={clsx(
              "aspect-square rounded-full tabular-nums",
              date === today && "bg-accent text-on-accent",
              date !== today && "hover:bg-hover",
              date !== today && (isSameMonth(date, day) ? "text-soft" : "text-faint"),
            )}
          >
            {dayOfMonth(date)}
          </button>
        ))}
    </div>
  );
}
