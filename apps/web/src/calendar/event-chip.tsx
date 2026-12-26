import { clsx } from "clsx";

import { useNow } from "../time/clock";
import { addDays, type Day } from "../time/days";
import { useFormat } from "../time/format";
import type { Placed } from "./lanes";
import { tones } from "./tones";

export function EventChip({ place, week }: { place: Placed; week: Day }) {
  const now = useNow();
  const { time } = useFormat();
  const { occurrence, lane, firstColumn, lastColumn } = place;
  const { title, ribbon, start, end, firstDay, lastDay, calendar } = occurrence;
  const past = end <= now;
  return (
    <div
      style={{
        ...tones(calendar),
        gridRow: lane + 2,
        gridColumn: `${firstColumn + 1} / ${lastColumn + 2}`,
      }}
      className={clsx(
        "calendar-color pointer-events-none z-1 mx-1.5 flex h-6.5 min-w-0 items-center gap-1.5 overflow-hidden rounded-[9px] text-[13px] font-semibold whitespace-nowrap",
        ribbon ? "px-2.5" : "px-1",
        ribbon && (past ? "bg-(--slab)/45 text-(--slab-soft)" : "bg-(--slab) text-(--slab-ink)"),
        !ribbon && past && "text-faint",
        firstDay < week && "-ml-3.5 rounded-l-none pl-5.5",
        lastDay > addDays(week, 6) && "-mr-3.5 rounded-r-none",
      )}
    >
      {!ribbon && <span className="h-4 w-1 shrink-0 rounded-xs bg-(--bar)" />}
      <span className="truncate">{title}</span>
      {!ribbon && <time className="ml-auto text-xs font-medium tabular-nums">{time(start)}</time>}
    </div>
  );
}
