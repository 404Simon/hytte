import { useTexts } from "../texts";
import type { Day } from "../time/days";
import { EventTile } from "./event-tile";
import { isOn, type Occurrence } from "./occurrences";

interface Props {
  day: Day;
  occurrences: Occurrence[];
  onOpen?: () => void;
}

export function DayEvents({ day, occurrences, onOpen }: Props) {
  const { calendar } = useTexts();
  const events = occurrences.filter((occurrence) => isOn(day, occurrence));
  if (events.length === 0) return <p className="py-3 text-faint">{calendar.nothing}</p>;
  return (
    <ul className="grid gap-2">
      {events.map((occurrence) => (
        <li key={occurrence.id}>
          <EventTile occurrence={occurrence} onOpen={onOpen} />
        </li>
      ))}
    </ul>
  );
}
