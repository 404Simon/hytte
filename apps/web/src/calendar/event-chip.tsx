import { clsx } from "clsx";

import { useNow } from "../time/clock";
import type { Day } from "../time/days";
import { useFormat } from "../time/format";
import type { Placed } from "./lanes";
import { slab, tones } from "./tones";

interface Props {
  place: Placed;
  row: number;
  first: Day;
  last: Day;
}

export function EventChip({ place, row, first, last }: Props) {
  const now = useNow();
  const { time } = useFormat();
  const { occurrence, firstColumn, lastColumn } = place;
  const { title, ribbon, start, end, firstDay, lastDay, calendar } = occurrence;
  const past = end <= now;
  return (
    <div
      style={{
        ...tones(calendar),
        gridRow: row,
        gridColumn: `${firstColumn + 1} / ${lastColumn + 2}`,
      }}
      className={clsx(
        "calendar-color pointer-events-none z-1 mx-1.5 flex h-6.5 min-w-0 items-center gap-1.5 overflow-hidden rounded-[9px] text-[13px] font-semibold whitespace-nowrap",
        ribbon ? "px-2.5" : "px-1",
        ribbon && slab(past),
        !ribbon && past && "text-faint",
        firstDay < first && "-ml-3.5 rounded-l-none pl-5.5",
        lastDay > last && "-mr-3.5 rounded-r-none",
      )}
    >
      {!ribbon && <span className="h-4 w-1 shrink-0 rounded-xs bg-(--bar)" />}
      <span className="truncate">{title}</span>
      {!ribbon && <time className="ml-auto text-xs font-medium tabular-nums">{time(start)}</time>}
    </div>
  );
}
