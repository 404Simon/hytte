import { useNavigate, useSearch } from "@tanstack/react-router";

import { useToday } from "../time/clock";
import { type Day, isSameMonth, startOfMonth } from "../time/days";

export function useDay() {
  const today = useToday();
  const { day = today } = useSearch({ strict: false });
  const navigate = useNavigate();

  function show(next: Day) {
    const search = next === today ? {} : { day: next };
    void navigate({ to: "/", search, viewTransition: !isSameMonth(day, next) });
  }

  function showMonth(month: Day) {
    show(isSameMonth(month, today) ? today : startOfMonth(month));
  }

  return { day, today, show, showMonth };
}
