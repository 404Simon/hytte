import type { CSSProperties } from "react";

import type { Calendar } from "../copy/copy";

export function tones({ color, preferences }: Calendar): CSSProperties {
  return { "--calendar": preferences.color ?? color };
}

export function slab(past: boolean): string {
  return past ? "bg-(--slab)/45 text-(--slab-soft)" : "bg-(--slab) text-(--slab-ink)";
}
