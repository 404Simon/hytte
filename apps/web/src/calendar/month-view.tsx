import { useState } from "react";

import { addDays, type Day, weeksOfMonth } from "../time/days";
import { DayDialog } from "./day-dialog";
import { MonthWeek } from "./month-week";
import { useOccurrences } from "./occurrences";
import { useCalendar } from "./use-calendar";
import { useHeight } from "./use-height";
import { WeekdayRow } from "./weekday-row";

export function MonthView() {
  const { day } = useCalendar();
  const weeks = weeksOfMonth(day);
  const [first = day] = weeks;
  const occurrences = useOccurrences(first, addDays(first, weeks.length * 7));
  const { ref, height } = useHeight();
  const [opened, setOpened] = useState<Day | null>(null);
  return (
    <>
      <WeekdayRow className="px-7 pb-1.5" />
      <div ref={ref} className="grid min-h-0 flex-1 auto-rows-fr px-3.5 pb-3">
        {weeks.map((week) => (
          <MonthWeek
            key={week}
            first={week}
            month={day}
            occurrences={occurrences}
            height={height / weeks.length}
            onOpen={setOpened}
          />
        ))}
      </div>
      <DayDialog day={opened} occurrences={occurrences} onClose={() => setOpened(null)} />
    </>
  );
}
