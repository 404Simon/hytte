import { useSearch } from "@tanstack/react-router";

import type { Day } from "../time/days";
import { useFormat } from "../time/format";
import { Dialog } from "../ui/dialog";
import { DayEvents } from "./day-events";
import type { Place } from "./use-calendar";
import type { Occurrence } from "./occurrences";

interface Props {
  day: Day | null;
  occurrences: Occurrence[];
  onClose: () => void;
}

export function DayDialog({ day, occurrences, onClose }: Props) {
  const { longDay } = useFormat();
  const { event }: Place = useSearch({ strict: false });
  return (
    <Dialog
      open={day !== null && event === undefined}
      onClose={onClose}
      title={day === null ? "" : longDay(day)}
    >
      {day !== null && <DayEvents day={day} occurrences={occurrences} />}
    </Dialog>
  );
}
