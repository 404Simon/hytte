import { create } from "zustand";
import { persist } from "zustand/middleware";

import type { CalendarId } from "../api/schema";

export const useHiddenCalendars = create<{ hidden: CalendarId[] }>()(
  persist((): { hidden: CalendarId[] } => ({ hidden: [] }), { name: "hidden-calendars" }),
);

export function toggleCalendar(id: CalendarId) {
  useHiddenCalendars.setState(({ hidden }) => ({
    hidden: hidden.includes(id) ? hidden.filter((other) => other !== id) : [...hidden, id],
  }));
}
