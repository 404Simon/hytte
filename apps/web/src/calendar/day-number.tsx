import { clsx } from "clsx";

import { type Day, dayOfMonth } from "../time/days";
import { useCalendar } from "./use-calendar";

export function DayNumber({ day, className }: { day: Day; className?: string }) {
  const { today } = useCalendar();
  return (
    <span
      className={clsx(
        "poster grid size-8.5 place-items-center rounded-full pb-px text-[1.7rem] tabular-nums",
        day === today ? "bg-accent text-on-accent" : className,
      )}
    >
      {dayOfMonth(day)}
    </span>
  );
}
