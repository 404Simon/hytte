import type { Schemas } from "../api/client";
import { useToday } from "../time/clock";
import type { Day } from "../time/days";
import { useFormat } from "../time/format";
import { ownZone } from "../time/moments";
import { nextOccurrence } from "../wasm/hytte_wasm";

interface ScheduleText {
  date: Day;
  text: string;
}

export function useScheduleText(): (schedule: Schemas["Schedule"]) => ScheduleText {
  const today = useToday();
  const { longDay, time } = useFormat();
  return (schedule) => {
    const { date, allDay, start, firstDay } = nextOccurrence(schedule, today, ownZone());
    const day = longDay(firstDay);
    return { date, text: allDay ? day : `${day}, ${time(start)}` };
  };
}
