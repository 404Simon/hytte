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

export function localMoment(time: number): Moment {
  const minute = Math.floor(time / MINUTE) - new Date(time).getTimezoneOffset();
  return momentAt(minute * MINUTE);
}

function now(): Moment {
  return localMoment(Date.now());
}

export function useNow(): Moment {
  return useSyncExternalStore(subscribe, now);
}

export function useToday(): Day {
  return dayOf(useNow());
}
