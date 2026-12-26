import { clsx } from "clsx";

import { fill, useTexts } from "../texts";
import { EventLink } from "../event/event-link";
import { useNow } from "../time/clock";
import { useFormat } from "../time/format";
import type { Occurrence } from "./occurrences";
import { slab, tones } from "./tones";

export function EventTile({ occurrence }: { occurrence: Occurrence }) {
  const now = useNow();
  const { title, location, calendar, end } = occurrence;
  return (
    <EventLink
      occurrence={occurrence}
      style={tones(calendar)}
      className={clsx(
        "calendar-color flex items-center justify-between gap-3 rounded-[17px] px-4 py-3 transition ease-out hover:brightness-105 active:scale-98",
        slab(end <= now),
      )}
    >
      <div className="min-w-0">
        <h3 className="poster text-[1.65rem]">{title}</h3>
        <p className="truncate text-sm font-semibold text-(--slab-soft)">
          {location || calendar.name}
        </p>
      </div>
      <p className="shrink-0 text-right font-semibold tabular-nums">
        <When occurrence={occurrence} />
      </p>
    </EventLink>
  );
}

function When({ occurrence: { ribbon, allDay, start, end, firstDay, lastDay } }: Props) {
  const { calendar } = useTexts();
  const { time, shortDay } = useFormat();
  if (ribbon) {
    return allDay && firstDay === lastDay
      ? calendar.allDay
      : fill(calendar.until, { day: shortDay(lastDay) });
  }
  return (
    <>
      {time(start)}
      <span className="block text-sm text-(--slab-soft)">{time(end)}</span>
    </>
  );
}

interface Props {
  occurrence: Occurrence;
}
