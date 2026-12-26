import { clsx } from "clsx";

import { useTexts } from "../texts";
import { addDays, type Day, dayOfMonth, isSameMonth, weekFrom, weeksOfMonth } from "../time/days";
import { useDayName, useFormat } from "../time/format";
import { DayEvents } from "./day-events";
import { DayNumber } from "./day-number";
import { isOn, type Occurrence, useOccurrences } from "./occurrences";
import { tones } from "./tones";
import { useCalendar } from "./use-calendar";
import { WeekdayRow } from "./weekday-row";

export function CompactMonth() {
  const { day } = useCalendar();
  const weeks = weeksOfMonth(day);
  const [first = day] = weeks;
  const occurrences = useOccurrences(first, addDays(first, (weeks.length + 1) * 7));
  return (
    <div className="flex min-h-0 flex-1 max-fold:flex-col fold:grid fold:grid-cols-[1.12fr_1fr]">
      <div className="flex shrink-0 flex-col fold:min-h-0">
        <WeekdayRow className="px-2 pb-1 text-center" />
        <div
          data-slides
          className="grid auto-rows-[50px] grid-cols-7 px-2 fold:min-h-0 fold:flex-1 fold:auto-rows-fr fold:pb-2"
        >
          {weeks.flatMap(weekFrom).map((date) => (
            <DayCell key={date} date={date} occurrences={occurrences} />
          ))}
        </div>
      </div>
      <NextDays day={day} occurrences={occurrences} />
    </div>
  );
}

function DayCell({ date, occurrences }: { date: Day; occurrences: Occurrence[] }) {
  const { day, today, show } = useCalendar();
  const { longDay } = useFormat();
  const events = occurrences.filter((occurrence) => isOn(date, occurrence)).slice(0, 4);
  return (
    <button
      type="button"
      aria-label={longDay(date)}
      aria-pressed={date === day}
      aria-current={date === today ? "date" : undefined}
      onClick={() => show(date)}
      className={clsx(
        "flex flex-col items-center gap-0.5 rounded-2xl pt-1 transition-colors hover:bg-raised",
        date === day && "bg-raised",
      )}
    >
      <DayNumber day={date} className={clsx(!isSameMonth(date, day) && "text-faint")} />
      <span className="flex h-1.5 gap-[3px]">
        {events.map(({ id, ribbon, calendar }) => (
          <span
            key={id}
            style={tones(calendar)}
            className={clsx(
              "calendar-color h-1.5 rounded-full bg-(--bar)",
              ribbon ? "w-3" : "w-1.5",
            )}
          />
        ))}
      </span>
    </button>
  );
}

function NextDays({ day, occurrences }: { day: Day; occurrences: Occurrence[] }) {
  const { calendar } = useTexts();
  const dayName = useDayName();
  const days = weekFrom(day).filter(
    (date) => date === day || occurrences.some(({ firstDay }) => firstDay === date),
  );
  return (
    <section
      aria-label={calendar.events}
      tabIndex={0}
      className="min-h-0 flex-1 overflow-auto px-4 pt-1 pb-24"
    >
      {days.map((date) => (
        <section key={date} aria-label={dayName(date)} className="mb-5">
          <h2 className="poster mb-2.5 px-1 text-3xl">
            {dayName(date)} <span className="text-faint">{dayOfMonth(date)}</span>
          </h2>
          <DayEvents
            day={date}
            occurrences={
              date === day ? occurrences : occurrences.filter(({ firstDay }) => firstDay === date)
            }
          />
        </section>
      ))}
    </section>
  );
}
