import { useSearch } from "@tanstack/react-router";

import { startCreating } from "../event/use-editor";
import { useTexts } from "../texts";
import type { Day } from "../time/days";
import { useFormat } from "../time/format";
import { Button } from "../ui/button";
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
  const { editor } = useTexts();
  const { longDay } = useFormat();
  const { event }: Place = useSearch({ strict: false });
  return (
    <Dialog
      open={day !== null && event === undefined}
      onClose={onClose}
      title={day === null ? "" : longDay(day)}
    >
      {day !== null && (
        <>
          <DayEvents day={day} occurrences={occurrences} />
          <Button
            look="quiet"
            onClick={() => {
              onClose();
              startCreating(day);
            }}
            className="mt-5 w-full"
          >
            {editor.create}
          </Button>
        </>
      )}
    </Dialog>
  );
}
