import { useCallback, useSyncExternalStore } from "react";

export const PHONE = "(width < 37.5rem)";
export const DESKTOP = "(width >= 62.5rem)";

export function useMedia(query: string): boolean {
  const subscribe = useCallback(
    (changed: () => void) => {
      const media = matchMedia(query);
      media.addEventListener("change", changed);
      return () => media.removeEventListener("change", changed);
    },
    [query],
  );
  return useSyncExternalStore(subscribe, () => matchMedia(query).matches);
}
