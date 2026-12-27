import { Link } from "@tanstack/react-router";
import { Repeat } from "lucide-react";

import type { Occurrence } from "../calendar/occurrences";
import { slab, tones } from "../calendar/tones";
import { useTexts } from "../texts";
import { useNow } from "../time/clock";
import { yearOf } from "../time/days";
import { useFormat } from "../time/format";
import { dayOf } from "../time/moments";
import { closeSearch } from "./use-search";

export function ResultLink({ occurrence }: { occurrence: Occurrence }) {
  const { calendar: texts } = useTexts();
  const { shortDate, shortDay, shortWeekday, time } = useFormat();
  const now = useNow();
  const today = dayOf(now);
  const { id, title, location, calendar, event, allDay, start, end, firstDay } = occurrence;
  const thisYear = yearOf(firstDay) === yearOf(today);
  return (
    <Link
      to="/"
      search={(previous) => ({
        ...previous,
        day: firstDay === today ? undefined : firstDay,
        event: id,
      })}
      onClick={closeSearch}
      data-stop
      style={tones(calendar)}
      className={`calendar-color flex items-center justify-between gap-3 rounded-[17px] px-4 py-2.5 transition ease-out hover:brightness-105 active:scale-98 ${slab(end <= now)}`}
    >
      <span className="min-w-0">
        <span className="poster block text-2xl">{title}</span>
        <span className="block truncate text-sm font-semibold text-(--slab-soft)">
          {location || calendar.name}
        </span>
      </span>
      <span className="shrink-0 text-right font-semibold tabular-nums">
        {thisYear ? `${shortWeekday(firstDay)} ${shortDay(firstDay)}` : shortDate(firstDay)}
        <span className="flex items-center justify-end gap-1.5 text-sm text-(--slab-soft)">
          {event.schedule.repeat && <Repeat size={14} aria-label={texts.repeating} />}
          {allDay ? texts.allDay : time(start)}
        </span>
      </span>
    </Link>
  );
}
