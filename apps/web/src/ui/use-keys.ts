import { useEffect, useEffectEvent } from "react";

export function useKeys(actions: Record<string, () => void>) {
  const onKeyDown = useEffectEvent((event: KeyboardEvent) => {
    const elsewhere =
      event.target instanceof Element &&
      event.target.closest("input:not([type=checkbox]), select, textarea, [role=dialog]") !== null;
    if (elsewhere || event.metaKey || event.ctrlKey || event.altKey) return;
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
