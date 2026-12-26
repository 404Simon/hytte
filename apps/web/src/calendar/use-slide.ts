import { type RefObject, useLayoutEffect, useRef } from "react";

import type { Day } from "../time/days";
import type { View } from "./use-calendar";

const TIMING = { duration: 140, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)" };

export function useSlide(ref: RefObject<HTMLElement | null>, view: View, day: Day) {
  const before = useRef({ view, day });
  useLayoutEffect(() => {
    const previous = before.current;
    before.current = { view, day };
    if (previous.view !== view || previous.day === day) return;
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const from = { translate: day > previous.day ? "2rem" : "-2rem", opacity: 0.3 };
    for (const part of ref.current?.querySelectorAll("[data-slides]") ?? []) {
      part.animate([from, { translate: "0", opacity: 1 }], TIMING);
    }
  }, [ref, view, day]);
}
