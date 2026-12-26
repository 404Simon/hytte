import type { Day } from "../time/days";
import { useFormat } from "../time/format";
import { Dialog } from "../ui/dialog";
import { DayEvents } from "./day-events";
import type { Occurrence } from "./occurrences";

interface Props {
  day: Day | null;
  occurrences: Occurrence[];
  onClose: () => void;
}

export function DayDialog({ day, occurrences, onClose }: Props) {
  const { longDay } = useFormat();
  return (
    <Dialog open={day !== null} onClose={onClose} title={day === null ? "" : longDay(day)}>
      {day !== null && <DayEvents day={day} occurrences={occurrences} />}
    </Dialog>
  );
}
