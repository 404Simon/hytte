import { clsx } from "clsx";

import { fill, useTexts } from "../texts";
import { addDays, type Day, isSameMonth, WEEK } from "../time/days";
import { useFormat } from "../time/format";
import { DayNumber } from "./day-number";
import { EventChip } from "./event-chip";
import { lanesOf, raise } from "./lanes";
import type { Occurrence } from "./occurrences";
import { useCalendar } from "./use-calendar";

const DAY_HEIGHT = 45;
const LANE_HEIGHT = 29;
const MORE_HEIGHT = 18;

interface Props {
  first: Day;
  month: Day;
  occurrences: Occurrence[];
  height: number;
  onOpen: (day: Day) => void;
}

export function MonthWeek({ first, month, occurrences, height, onOpen }: Props) {
  const { calendar } = useTexts();
  const { longDay } = useFormat();
  const { today, openEvent } = useCalendar();
  const arranged = lanesOf(occurrences, first, WEEK.length);
  const room = height - DAY_HEIGHT;
  const lanes = Math.max(0, ...arranged.map(({ lane }) => lane + 1));
  const shownLanes = lanes > lanesIn(room) ? lanesIn(room - MORE_HEIGHT) : lanes;
  const placed = raise(arranged, openEvent, shownLanes - 1);
  const hiddenOn = (column: number) =>
    placed.filter(
      ({ lane, firstColumn, lastColumn }) =>
        lane >= shownLanes && firstColumn <= column && column <= lastColumn,
    ).length;

  return (
    <div className="relative grid min-h-0 auto-rows-[26px] grid-cols-7 grid-rows-[42px] gap-y-[3px] overflow-hidden">
      {WEEK.map((column) => {
        const day = addDays(first, column);
        return (
          <button
            key={day}
            type="button"
            aria-label={longDay(day)}
            aria-current={day === today ? "date" : undefined}
            onClick={() => onOpen(day)}
            style={{ gridColumn: `${column + 1} / ${column + 2}` }}
            className="absolute inset-x-0.5 top-0 bottom-[3px] flex items-start rounded-2xl px-1 py-1 transition-colors hover:bg-raised"
          >
            <DayNumber
              day={day}
              className={clsx((!isSameMonth(day, month) || column > 4) && "text-faint")}
            />
          </button>
        );
      })}
      {placed
        .filter(({ lane }) => lane < shownLanes)
        .map((place) => (
          <EventChip
            key={place.occurrence.id}
            place={place}
            row={place.lane + 2}
            first={first}
            last={addDays(first, 6)}
          />
        ))}
      {WEEK.map((column) => ({ column, count: hiddenOn(column) }))
        .filter(({ count }) => count > 0)
        .map(({ column, count }) => (
          <button
            key={column}
            type="button"
            onClick={() => onOpen(addDays(first, column))}
            style={{ gridColumn: column + 1, gridRow: shownLanes + 2 }}
            className="z-1 mx-1.5 px-2 text-left text-xs font-semibold text-soft hover:text-ink"
          >
            {fill(calendar.more, { count: String(count) })}
          </button>
        ))}
    </div>
  );
}

function lanesIn(space: number): number {
  return Math.max(0, Math.floor(space / LANE_HEIGHT));
}
