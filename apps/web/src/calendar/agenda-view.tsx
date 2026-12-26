import { clsx } from "clsx";

import { useTexts } from "../texts";
import { addDays, type Day, dayOfMonth } from "../time/days";
import { useFormat } from "../time/format";
import { DayEvents } from "./day-events";
import { type Occurrence, useOccurrences } from "./occurrences";
import { useCalendar } from "./use-calendar";

const DAYS = 90;

export function AgendaView() {
  const { calendar } = useTexts();
  const { day } = useCalendar();
  const occurrences = useOccurrences(day, addDays(day, DAYS));
  const byDay = Map.groupBy(occurrences, ({ firstDay }) => (firstDay < day ? day : firstDay));
  const days = [...byDay].toSorted(([a], [b]) => a.localeCompare(b));
  return (
    <section
      aria-label={calendar.views.agenda}
      tabIndex={0}
      className="@container min-h-0 flex-1 overflow-auto px-4 pb-28 desktop:px-7"
    >
      {days.length === 0 && <p className="py-3 text-faint">{calendar.nothing}</p>}
      <div className="grid gap-x-12 @4xl:grid-cols-2">
        {days.map(([date, events]) => (
          <AgendaDay key={date} date={date} events={events} />
        ))}
      </div>
    </section>
  );
}

function AgendaDay({ date, events }: { date: Day; events: Occurrence[] }) {
  const { calendar } = useTexts();
  const { longDay, shortWeekday } = useFormat();
  const { today } = useCalendar();
  return (
    <section
      aria-label={longDay(date)}
      className="grid grid-cols-[3.6rem_1fr] gap-2 py-3 desktop:grid-cols-[5.75rem_1fr] desktop:gap-3.5"
    >
      <h2 className={clsx("sticky top-0 self-start", date === today && "text-accent-text")}>
        <span className="poster block text-[2.6rem] desktop:text-[3.25rem]">
          {dayOfMonth(date)}
        </span>
        <span className="text-sm font-semibold">
          {date === today ? calendar.today : shortWeekday(date)}
        </span>
      </h2>
      <DayEvents day={date} occurrences={events} />
    </section>
  );
}
