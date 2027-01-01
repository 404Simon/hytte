import { clsx } from "clsx";

import { useToday } from "../time/clock";
import {
  addDays,
  type Day,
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
  const { letter } = useFormat();
  const { day, view } = useCalendar();
  const today = useToday();
  return (
    <div className="text-center text-xs font-semibold">
      <div className="grid grid-cols-7">
        {WEEK.map((weekday) => (
          <span key={weekday} className="py-1 text-faint">
            {letter(addDays(startOfWeek(today), weekday))}
          </span>
        ))}
      </div>
      {weeksOfMonth(day).map((week) => (
        <MiniWeek key={week} week={week} shown={view === "week" && week === startOfWeek(day)} />
      ))}
    </div>
  );
}

function MiniWeek({ week, shown }: { week: Day; shown: boolean }) {
  const { longDay } = useFormat();
  const { day, show } = useCalendar();
  const today = useToday();

  function lookOf(date: Day) {
    if (date === today) return "bg-accent text-on-accent";
    if (date === day) return "bg-ink text-panel";
    if (shown) return "text-ink hover:bg-ink/15";
    return clsx("hover:bg-hover", isSameMonth(date, day) ? "text-soft" : "text-faint");
  }

  return (
    <div className={clsx("grid grid-cols-7 rounded-full", shown && "bg-ink/15")}>
      {weekFrom(week).map((date) => (
        <button
          key={date}
          type="button"
          aria-label={longDay(date)}
          aria-pressed={shown || date === day}
          onClick={() => show(date)}
          className={clsx("aspect-square rounded-full tabular-nums", lookOf(date))}
        >
          {dayOfMonth(date)}
        </button>
      ))}
    </div>
  );
}
