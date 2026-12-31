import { useNavigate, useSearch } from "@tanstack/react-router";

import { useToday } from "../time/clock";
import { addDays, addMonths, type Day, isSameMonth, startOfMonth, startOfWeek } from "../time/days";
import { useLayout } from "../shell/panels";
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
  const isNarrow = useLayout((layout) => layout.isNarrow);
  const daysInWeek = isNarrow ? 3 : 7;
  const complete = ({ view = phone ? "agenda" : "month", day = today }: Place): Position => ({
    view,
    day,
  });
  const { view, day } = complete(search);

  function go(change: (current: Position) => Partial<Position>) {
    void navigate({
      to: "/",
      search: (previous: Place) => {
        const current = complete(previous);
        const { view: nextView, day: nextDay } = { ...current, ...change(current) };
        return placeOf(nextView, nextDay, previous.event);
      },
    });
  }

  function placeOf(shownView: View, shownDay: Day, event: string | undefined): Place {
    return {
      view: shownView,
      ...(shownDay !== today && { day: shownDay }),
      ...(event !== undefined && { event }),
    };
  }

  function stepFrom(current: Position, direction: 1 | -1): Day {
    if (current.view === "week") return addDays(current.day, direction * daysInWeek);
    const month = addMonths(current.day, direction);
    return isSameMonth(month, today) ? today : month;
  }

  return {
    today,
    day,
    first: firstShown({ view, day }, daysInWeek),
    view,
    openEvent: search.event,
    daysInWeek,
    step: (direction: 1 | -1) => go((current) => ({ day: stepFrom(current, direction) })),
    show: (next: Day) => go(() => ({ day: next })),
    placeIn: (next: View) => placeOf(next, day, search.event),
    switchTo: (next: View) => go(() => ({ view: next })),
  };
}

function firstShown({ view, day }: Position, daysInWeek: number): Day {
  if (view === "month") return startOfWeek(startOfMonth(day));
  return view === "week" && daysInWeek === 7 ? startOfWeek(day) : day;
}
