import { clsx } from "clsx";

import { usePanel } from "../shell/panels";
import { useTexts } from "../texts";
import { addDays, type Day, isSameMonth, weekFrom, weeksOfMonth } from "../time/days";
import { useFormat } from "../time/format";
import { useDayDialog } from "./day-dialog";
import { DayNumber } from "./day-number";
import { isOn, type Occurrence, useOccurrences } from "./occurrences";
import { tones } from "./tones";
import { Upcoming } from "./upcoming";
import { useCalendar } from "./use-calendar";
import { WeekdayRow } from "./weekday-row";

export function CompactMonth() {
  const { calendar } = useTexts();
  const { day, show } = useCalendar();
  const agendaShown = usePanel("agenda");
  const weeks = weeksOfMonth(day);
  const [first = day] = weeks;
  const occurrences = useOccurrences(first, addDays(first, weeks.length * 7));
  const { openDay, dialog } = useDayDialog(occurrences);
  return (
    <>
      <WeekdayRow className="px-2 pb-1 text-center" />
      <div
        data-slides
        className={clsx(
          "grid shrink-0 grid-cols-7 px-2",
          agendaShown ? "flex-1 auto-rows-fr pb-2" : "auto-rows-[50px]",
        )}
      >
        {weeks.flatMap(weekFrom).map((date) => (
          <DayCell
            key={date}
            date={date}
            occurrences={occurrences}
            selected={!agendaShown && date === day}
            onPress={agendaShown ? openDay : show}
          />
        ))}
      </div>
      {dialog}
      {!agendaShown && (
        <section
          aria-label={calendar.events}
          tabIndex={0}
          className="min-h-0 flex-1 overflow-auto px-4 pt-1 pb-24"
        >
          <Upcoming from={day} days={7} />
        </section>
      )}
    </>
  );
}

interface DayCellProps {
  date: Day;
  occurrences: Occurrence[];
  selected: boolean;
  onPress: (day: Day) => void;
}

function DayCell({ date, occurrences, selected, onPress }: DayCellProps) {
  const { day, today } = useCalendar();
  const { longDay } = useFormat();
  const events = occurrences.filter((occurrence) => isOn(date, occurrence)).slice(0, 4);
  return (
    <button
      type="button"
      aria-label={longDay(date)}
      aria-pressed={selected}
      aria-current={date === today ? "date" : undefined}
      onClick={() => onPress(date)}
      className={clsx(
        "flex flex-col items-center gap-0.5 rounded-2xl pt-1 transition-colors hover:bg-raised",
        selected && "bg-raised",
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
