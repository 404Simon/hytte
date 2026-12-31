import { useDayName } from "../time/format";
import { addDays, type Day, dayOfMonth } from "../time/days";
import { DayEvents } from "./day-events";
import { useOccurrences } from "./occurrences";

export function Upcoming({ from, days }: { from: Day; days: number }) {
  const dayName = useDayName();
  const occurrences = useOccurrences(from, addDays(from, days));
  const startingOn = (date: Day) => occurrences.filter(({ firstDay }) => firstDay === date);
  return Array.from({ length: days }, (_, index) => addDays(from, index))
    .filter((date) => date === from || startingOn(date).length > 0)
    .map((date) => (
      <section key={date} aria-label={dayName(date)} className="mb-5">
        <h2 className="poster mb-2.5 px-1 text-3xl">
          {dayName(date)} <span className="text-faint">{dayOfMonth(date)}</span>
        </h2>
        <DayEvents day={date} occurrences={date === from ? occurrences : startingOn(date)} />
      </section>
    ));
}
