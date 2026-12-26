import { useSyncExternalStore } from "react";

import type { Day } from "./days";
import { dayOf, type Moment, momentAt } from "./moments";

const CHECK_EVERY = 10_000;
const MINUTE = 60_000;

function subscribe(changed: () => void) {
  const timer = setInterval(changed, CHECK_EVERY);
  document.addEventListener("visibilitychange", changed);
  return () => {
    clearInterval(timer);
    document.removeEventListener("visibilitychange", changed);
  };
}

function now(): Moment {
  const minute = Math.floor(Date.now() / MINUTE) - new Date().getTimezoneOffset();
  return momentAt(minute * MINUTE);
}

export function useNow(): Moment {
  return useSyncExternalStore(subscribe, now);
}

export function useToday(): Day {
  return dayOf(useNow());
}
