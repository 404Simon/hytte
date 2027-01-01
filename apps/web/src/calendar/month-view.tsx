import { addDays, weeksOfMonth } from "../time/days";
import { useDayDialog } from "./day-dialog";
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
  const { openDay, dialog } = useDayDialog(occurrences);
  return (
    <>
      <WeekdayRow className="px-7 pb-1.5" />
      <div ref={ref} data-slides className="grid min-h-0 flex-1 auto-rows-fr px-3.5 pb-3">
        {weeks.map((week) => (
          <MonthWeek
            key={week}
            first={week}
            month={day}
            occurrences={occurrences}
            height={height / weeks.length}
            onOpen={openDay}
          />
        ))}
      </div>
      {dialog}
    </>
  );
}
