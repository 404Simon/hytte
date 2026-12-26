import { clsx } from "clsx";

import { EventLink } from "../event/event-link";
import { useNow } from "../time/clock";
import { useFormat } from "../time/format";
import type { PlacedBlock } from "./day-columns";
import { slab, tones } from "./tones";

export function TimeBlock({ block, hour }: { block: PlacedBlock; hour: number }) {
  const now = useNow();
  const { time } = useFormat();
  const { occurrence, from, to, column, columns } = block;
  const { title, location, calendar, start, end } = occurrence;
  const minutes = to - from;
  return (
    <EventLink
      occurrence={occurrence}
      style={{
        ...tones(calendar),
        top: (from / 60) * hour,
        height: (minutes / 60) * hour - 2,
        left: `${(column / columns) * 100}%`,
        width: `${100 / columns}%`,
      }}
      className={clsx(
        "calendar-color absolute overflow-hidden rounded-[13px] px-2.5 ring-2 ring-panel transition hover:z-1 hover:brightness-105",
        minutes < 45 ? "py-0.5" : "py-2",
        slab(end <= now),
      )}
    >
      <h3 className="poster text-xl leading-[0.95] desktop:text-[1.4rem]">{title}</h3>
      {minutes >= 60 && (
        <p className="mt-0.5 truncate text-xs font-semibold text-(--slab-soft) tabular-nums">
          {time(start)}
          <span className="max-desktop:hidden"> – {time(end)}</span>
        </p>
      )}
      {minutes >= 90 && (
        <p className="truncate text-xs font-semibold text-(--slab-soft) max-fold:hidden">
          {location}
        </p>
      )}
    </EventLink>
  );
}
