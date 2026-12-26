import type { Occurrence } from "../calendar/occurrences";
import { useTexts } from "../texts";
import { useFormat } from "../time/format";
import { dayOf } from "../time/moments";

export function When({ occurrence }: { occurrence: Occurrence }) {
  const { calendar } = useTexts();
  const { longDay, time } = useFormat();
  const { allDay, start, end, firstDay, lastDay } = occurrence;
  const endDay = allDay ? lastDay : dayOf(end);
  const oneDay = endDay === firstDay;
  if (oneDay || !allDay) {
    return (
      <div className="mt-3 font-semibold tabular-nums">
        <p>{longDay(firstDay)}</p>
        <p className="text-(--slab-soft)">
          {allDay ? calendar.allDay : `${time(start)} – `}
          {!allDay && !oneDay && `${longDay(endDay)}, `}
          {!allDay && time(end)}
        </p>
      </div>
    );
  }
  return (
    <p className="mt-3 font-semibold">
      {longDay(firstDay)} –<br />
      {longDay(endDay)}
    </p>
  );
}
