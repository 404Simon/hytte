import { type RefObject, useEffect, useEffectEvent } from "react";

import { wheelSwipes } from "./wheel-swipes";

const FINGER_DISTANCE = 40;

export function useSwipe(ref: RefObject<HTMLElement | null>, onSwipe: (direction: 1 | -1) => void) {
  const swipe = useEffectEvent((distance: number) => onSwipe(distance > 0 ? 1 : -1));

  useEffect(() => {
    const element = ref.current;
    if (element === null) return;
    const listening = new AbortController();
    const options = { passive: true, signal: listening.signal };
    const completesSwipe = wheelSwipes();
    let start: Touch | undefined;

    element.addEventListener(
      "touchstart",
      ({ touches }) => {
        start = touches.length === 1 ? touches[0] : undefined;
      },
      options,
    );
    element.addEventListener(
      "touchmove",
      ({ touches: [finger] }) => {
        if (start === undefined || finger === undefined) return;
        const across = start.clientX - finger.clientX;
        const down = start.clientY - finger.clientY;
        if (Math.abs(across) < FINGER_DISTANCE || Math.abs(across) < 2 * Math.abs(down)) return;
        start = undefined;
        swipe(across);
      },
      options,
    );
    element.addEventListener(
      "wheel",
      (event) => {
        if (completesSwipe(event)) swipe(event.deltaX);
      },
      options,
    );
    return () => listening.abort();
  }, [ref]);
}
