import { create } from "zustand";
import { persist } from "zustand/middleware";

import type { CalendarId } from "../api/schema";
import { type Calendar, listedProjects, useCopy } from "../copy/copy";

export const useHiddenCalendars = create<{ hidden: CalendarId[] }>()(
  persist((): { hidden: CalendarId[] } => ({ hidden: [] }), { name: "hidden-calendars" }),
);

export function setCalendarsShown(calendars: Calendar[], shown: boolean) {
  const ids = calendars.map(({ id }) => id);
  useHiddenCalendars.setState(({ hidden }) => {
    const others = hidden.filter((id) => !ids.includes(id));
    return { hidden: shown ? others : [...others, ...ids] };
  });
}

export function toggleOnlyCalendar(calendar: Calendar) {
  const { hidden } = useHiddenCalendars.getState();
  const others = listedProjects(useCopy.getState())
    .flatMap(({ calendars }) => calendars)
    .filter(({ id }) => id !== calendar.id);
  const wasOnlyOne = [calendar, ...others].every(({ id }) => hidden.includes(id));
  setCalendarsShown([calendar], true);
  setCalendarsShown(others, wasOnlyOne);
}
