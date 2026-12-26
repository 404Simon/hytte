import { useEffect, useEffectEvent } from "react";

import { useCalendar } from "./use-calendar";

export function useShortcuts() {
  const { today, step, show, switchTo } = useCalendar();

  const onKeyDown = useEffectEvent((event: KeyboardEvent) => {
    const elsewhere =
      event.target instanceof Element && event.target.closest("input, [role=dialog]") !== null;
    if (elsewhere || event.metaKey || event.ctrlKey || event.altKey) return;
    const actions: Record<string, () => void> = {
      ArrowLeft: () => step(-1),
      ArrowRight: () => step(1),
      t: () => show(today),
      m: () => switchTo("month"),
      w: () => switchTo("week"),
      a: () => switchTo("agenda"),
    };
    actions[event.key]?.();
  });

  useEffect(() => {
    const listener = (event: KeyboardEvent) => onKeyDown(event);
    document.addEventListener("keydown", listener);
    return () => document.removeEventListener("keydown", listener);
  }, []);
}
