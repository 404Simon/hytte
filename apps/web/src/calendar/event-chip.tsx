import { clsx } from "clsx";

import { EventLink } from "../event/event-link";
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
    <EventLink
      occurrence={occurrence}
      style={{
        ...tones(calendar),
        gridRow: row,
        gridColumn: `${firstColumn + 1} / ${lastColumn + 2}`,
      }}
      className={clsx(
        "calendar-color @container z-1 mx-1.5 flex h-6.5 min-w-0 items-center gap-1.5 overflow-hidden rounded-[9px] text-[13px] font-semibold whitespace-nowrap",
        ribbon
          ? "px-2.5 hover:brightness-105"
          : "px-1 hover:bg-(--slab)/55 aria-[current=page]:bg-(--slab)",
        ribbon && slab(past),
        !ribbon && past && "text-faint data-related:text-ink",
        firstDay < first && "-ml-3.5 rounded-l-none pl-5.5",
        lastDay > last && "-mr-3.5 rounded-r-none",
      )}
    >
      {!ribbon && <span className="h-4 w-1 shrink-0 rounded-xs bg-(--bar)" />}
      <span className="truncate">{title}</span>
      {!ribbon && (
        <time className="ml-auto hidden text-xs font-medium tabular-nums @[8.5rem]:block">
          {time(start)}
        </time>
      )}
    </EventLink>
  );
}
