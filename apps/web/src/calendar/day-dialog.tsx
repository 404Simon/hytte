import { useState } from "react";

import { startCreating } from "../event/use-editor";
import { useTexts } from "../texts";
import type { Day } from "../time/days";
import { useFormat } from "../time/format";
import { Button } from "../ui/button";
import { Dialog } from "../ui/dialog";
import { DayEvents } from "./day-events";
import { isOn, type Occurrence } from "./occurrences";

interface Props {
  day: Day | null;
  occurrences: Occurrence[];
  onClose: () => void;
}

export function useDayDialog(occurrences: Occurrence[]) {
  const [opened, setOpened] = useState<Day | null>(null);
  return {
    openDay: (day: Day) => {
      if (occurrences.some((occurrence) => isOn(day, occurrence))) setOpened(day);
      else startCreating(day);
    },
    dialog: <DayDialog day={opened} occurrences={occurrences} onClose={() => setOpened(null)} />,
  };
}

function DayDialog({ day, occurrences, onClose }: Props) {
  const { editor } = useTexts();
  const { longDay } = useFormat();
  return (
    <Dialog open={day !== null} onClose={onClose} title={day === null ? "" : longDay(day)}>
      {day !== null && (
        <>
          <DayEvents day={day} occurrences={occurrences} onOpen={onClose} />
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
