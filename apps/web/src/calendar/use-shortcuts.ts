import { useEffect, useEffectEvent } from "react";

import { startCreating } from "../event/use-editor";
import { useCalendar } from "./use-calendar";

export function useShortcuts() {
  const { day, today, step, show, switchTo } = useCalendar();

  const onKeyDown = useEffectEvent((event: KeyboardEvent) => {
    const elsewhere =
      event.target instanceof Element &&
      event.target.closest("input, select, [role=dialog]") !== null;
    if (elsewhere || event.metaKey || event.ctrlKey || event.altKey) return;
    const actions: Record<string, () => void> = {
      ArrowLeft: () => step(-1),
      ArrowRight: () => step(1),
      n: () => startCreating(day),
      t: () => show(today),
      m: () => switchTo("month"),
      w: () => switchTo("week"),
      a: () => switchTo("agenda"),
    };
    const action = actions[event.key];
    if (action === undefined) return;
    event.preventDefault();
    action();
  });

  useEffect(() => {
    const listener = (event: KeyboardEvent) => onKeyDown(event);
    document.addEventListener("keydown", listener);
    return () => document.removeEventListener("keydown", listener);
  }, []);
}
