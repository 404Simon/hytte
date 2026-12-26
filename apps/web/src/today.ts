import { useSyncExternalStore } from "react";

const CHECK_EVERY = 30_000;

function subscribe(changed: () => void) {
  const timer = setInterval(changed, CHECK_EVERY);
  document.addEventListener("visibilitychange", changed);
  return () => {
    clearInterval(timer);
    document.removeEventListener("visibilitychange", changed);
  };
}

export function useToday(): Date {
  const day = useSyncExternalStore(subscribe, () => new Date().setHours(0, 0, 0, 0));
  return new Date(day);
}
