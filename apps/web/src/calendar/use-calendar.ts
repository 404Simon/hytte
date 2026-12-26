import { useNavigate, useSearch } from "@tanstack/react-router";

import { useToday } from "../time/clock";
import { addDays, addMonths, type Day, isSameMonth } from "../time/days";
import { PHONE, useMedia } from "../ui/use-media";

export const VIEWS = ["month", "week", "agenda"] as const;
export type View = (typeof VIEWS)[number];

interface Position {
  view: View;
  day: Day;
}

export interface Place extends Partial<Position> {
  event?: string | undefined;
}

export function useCalendar() {
  const today = useToday();
  const phone = useMedia(PHONE);
  const search: Place = useSearch({ strict: false });
  const navigate = useNavigate();
  const daysInWeek = phone ? 3 : 7;
  const complete = ({ view = phone ? "agenda" : "month", day = today }: Place): Position => ({
    view,
    day,
  });
  const { view, day } = complete(search);

  function go(change: (current: Position) => Partial<Position>) {
    const next = { view, day, ...change({ view, day }) };
    void navigate({
      to: "/",
      search: (previous: Place) => {
        const current = complete(previous);
        const place = { ...current, ...change(current) };
        return place.day === today ? { view: place.view } : place;
      },
      viewTransition:
        document.activeViewTransition == null &&
        (next.view !== view || !isSameMonth(next.day, day) || view === "week"),
    });
  }

  function stepFrom(current: Position, direction: 1 | -1): Day {
    if (current.view === "week") return addDays(current.day, direction * daysInWeek);
    const month = addMonths(current.day, direction);
    return isSameMonth(month, today) ? today : month;
  }

  return {
    today,
    day,
    view,
    daysInWeek,
    step: (direction: 1 | -1) => go((current) => ({ day: stepFrom(current, direction) })),
    show: (next: Day) => go(() => ({ day: next })),
    switchTo: (next: View) => go(() => ({ view: next })),
  };
}
