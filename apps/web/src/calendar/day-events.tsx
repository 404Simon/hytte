import { useTexts } from "../texts";
import { useNow } from "../time/clock";
import type { Day } from "../time/days";
import { dayOf } from "../time/moments";
import { EventTile } from "./event-tile";
import { isOn, type Occurrence } from "./occurrences";

interface Props {
  day: Day;
  occurrences: Occurrence[];
  onOpen?: () => void;
}

export function DayEvents({ day, occurrences, onOpen }: Props) {
  const { calendar } = useTexts();
  const now = useNow();
  const events = occurrences.filter((occurrence) => isOn(day, occurrence));
  if (events.length === 0) return <p className="py-3 text-faint">{calendar.nothing}</p>;
  const timed = events.filter(({ ribbon }) => !ribbon);
  const lastStarted = day === dayOf(now) && timed.findLast(({ start }) => start <= now);
  return (
    <ul className="grid content-start gap-2">
      {events.map((occurrence) => (
        <li key={occurrence.id}>
          <EventTile occurrence={occurrence} onOpen={onOpen} />
          {occurrence === lastStarted && <NowMark />}
        </li>
      ))}
    </ul>
  );
}

function NowMark() {
  return (
    <div className="relative mt-2 h-[2.5px] rounded-full bg-accent before:absolute before:-top-1 before:left-0 before:size-[11px] before:rounded-full before:bg-accent" />
  );
}
