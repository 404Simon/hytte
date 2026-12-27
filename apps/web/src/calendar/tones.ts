import type { CSSProperties } from "react";

import type { Calendar } from "../copy/copy";

export function tones({ color, preferences }: Calendar): CSSProperties {
  return { "--calendar": preferences.color ?? color };
}

export function slab(past: boolean): string {
  return past
    ? "bg-[color-mix(in_oklab,var(--slab)_45%,var(--color-panel))] text-(--slab-soft) data-related:bg-(--slab) data-related:text-(--slab-ink)"
    : "bg-(--slab) text-(--slab-ink)";
}
