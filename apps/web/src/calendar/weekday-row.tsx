import { clsx } from "clsx";

import { addDays, isSameMonth, startOfWeek, WEEK, weekdayOf } from "../time/days";
import { useFormat } from "../time/format";
import { useCalendar } from "./use-calendar";

export function WeekdayRow({ className }: { className?: string }) {
  const { shortWeekday } = useFormat();
  const { day, today } = useCalendar();
  const monday = startOfWeek(today);
  return (
    <div className={clsx("grid grid-cols-7 text-[13px] font-semibold text-faint", className)}>
      {WEEK.map((weekday) => (
        <span
          key={weekday}
          className={clsx(
            weekday === weekdayOf(today) && isSameMonth(day, today) && "text-accent-text",
          )}
        >
          {shortWeekday(addDays(monday, weekday))}
        </span>
      ))}
    </div>
  );
}
