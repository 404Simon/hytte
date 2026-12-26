import { clsx } from "clsx";
import { type MouseEvent, useLayoutEffect, useRef } from "react";

import { startCreating } from "../event/use-editor";
import { fill, useTexts } from "../texts";
import { useNow } from "../time/clock";
import { addDays, type Day, dayOfMonth } from "../time/days";
import { useFormat } from "../time/format";
import { addMilliseconds, atTime, minuteOf, momentAt } from "../time/moments";
import { blocksOn } from "./day-columns";
import { EventChip } from "./event-chip";
import { lanesOf } from "./lanes";
import { type Occurrence, useOccurrences } from "./occurrences";
import { TimeBlock } from "./time-block";
import { useCalendar } from "./use-calendar";

const HOUR = 56;
const HALF_HOUR = 1_800_000;
const MORNING = 7.5;
const HOURS = Array.from({ length: 23 }, (_, index) => index + 1);
const COLUMNS =
  "grid grid-cols-[2.6rem_repeat(var(--days),minmax(0,1fr))] fold:grid-cols-[3.25rem_repeat(var(--days),minmax(0,1fr))]";

export function WeekView() {
  const { first, today, daysInWeek } = useCalendar();
  const days = Array.from({ length: daysInWeek }, (_, index) => addDays(first, index));
  const occurrences = useOccurrences(first, addDays(first, daysInWeek));
  const { shortWeekday, longDay, hour: formatHour } = useFormat();
  const { calendar } = useTexts();
  const scroller = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    scroller.current?.scrollTo({ top: MORNING * HOUR });
  }, []);

  return (
    <div style={{ "--days": daysInWeek }} className="flex min-h-0 flex-1 flex-col pr-2 fold:pr-3.5">
      <div className={`overflow-hidden [scrollbar-gutter:stable] ${COLUMNS}`}>
        {days.map((date, index) => (
          <h2
            key={date}
            data-slides
            aria-label={longDay(date)}
            style={{ gridColumn: index + 2 }}
            className={clsx(
              "flex items-baseline gap-1.5 px-2 pb-2 text-sm font-semibold",
              date === today ? "text-accent-text" : "text-faint",
            )}
          >
            <span className={clsx("poster text-[2rem]", date !== today && "text-ink")}>
              {dayOfMonth(date)}
            </span>
            {shortWeekday(date)}
          </h2>
        ))}
      </div>
      <AllDay first={first} count={daysInWeek} occurrences={occurrences} />
      <section
        ref={scroller}
        aria-label={calendar.views.week}
        tabIndex={0}
        className="min-h-0 flex-1 overflow-x-hidden overflow-y-auto rounded-t-2xl [scrollbar-gutter:stable] max-fold:pb-24"
      >
        <div style={{ height: 24 * HOUR }} className={`relative ${COLUMNS}`}>
          {HOURS.map((hour) => (
            <span
              key={hour}
              style={{ top: hour * HOUR }}
              className="absolute left-0 w-9 -translate-y-1/2 text-right text-xs whitespace-nowrap text-faint tabular-nums fold:w-11"
            >
              {formatHour(momentAt(hour * 3_600_000))}
            </span>
          ))}
          {days.map((date, index) => (
            <DayColumn key={date} day={date} index={index} occurrences={occurrences} />
          ))}
        </div>
      </section>
    </div>
  );
}

function AllDay(props: { first: Day; count: number; occurrences: Occurrence[] }) {
  const { first, count, occurrences } = props;
  const placed = lanesOf(
    occurrences.filter(({ ribbon }) => ribbon),
    first,
    count,
  );
  if (placed.length === 0) return null;
  return (
    <div
      data-slides
      className="ml-[2.6rem] grid max-h-29 shrink-0 auto-rows-[26px] grid-cols-[repeat(var(--days),minmax(0,1fr))] gap-y-[3px] overflow-x-hidden overflow-y-auto pb-2 [scrollbar-gutter:stable] fold:ml-13"
    >
      {placed.map((place) => (
        <EventChip
          key={place.occurrence.id}
          place={place}
          row={place.lane + 1}
          first={first}
          last={addDays(first, count - 1)}
        />
      ))}
    </div>
  );
}

function DayColumn(props: { day: Day; index: number; occurrences: Occurrence[] }) {
  const { day, index, occurrences } = props;
  const { longDay } = useFormat();
  const { today } = useCalendar();
  const { editor } = useTexts();

  function create({ detail, nativeEvent }: MouseEvent) {
    const byKeyboard = detail === 0;
    const halfHours = Math.floor(nativeEvent.offsetY / (HOUR / 2));
    const start = addMilliseconds(atTime(day, "00:00"), halfHours * HALF_HOUR);
    startCreating(day, byKeyboard ? undefined : start);
  }

  return (
    <section
      data-slides
      aria-label={longDay(day)}
      style={{ gridColumn: index + 2 }}
      className={clsx("relative mx-0.5 rounded-2xl fold:mx-1", day === today && "bg-accent/7")}
    >
      <button
        type="button"
        aria-label={fill(editor.createOn, { day: longDay(day) })}
        onClick={create}
        className="absolute inset-0 rounded-2xl"
      />
      {blocksOn(day, occurrences).map((block) => (
        <TimeBlock key={block.occurrence.id} block={block} hour={HOUR} />
      ))}
      {day === today && <NowLine />}
    </section>
  );
}

function NowLine() {
  const now = useNow();
  return (
    <div
      style={{ top: (minuteOf(now) / 60) * HOUR }}
      className="pointer-events-none absolute inset-x-0 z-2 h-[2.5px] rounded-full bg-accent before:absolute before:-top-1 before:-left-1.5 before:size-[11px] before:rounded-full before:bg-accent"
    />
  );
}
