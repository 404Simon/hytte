import { useSyncExternalStore } from "react";
import { create } from "zustand";
import { persist } from "zustand/middleware";

export type Panel = "sidebar" | "agenda";

interface Layout {
  shown: Panel[];
  canShowAgenda: boolean;
  agenda: number;
  isNarrow: boolean;
}

const PHONE_BELOW = 600;
const WIDE_FROM = 1360;
const GAP = 8;
const COLLAPSED = 76;
const SMALLEST_MAIN = 328;
const ROOMY_MAIN = 540;

const usePanels = create<{ open: Panel[] }>()(
  persist((): { open: Panel[] } => ({ open: ["sidebar", "agenda"] }), { name: "panels" }),
);

function layoutOf(width: number, open: Panel[]): Layout {
  const agenda = width < WIDE_FROM ? 320 : 368;
  if (width < PHONE_BELOW) return { shown: [], canShowAgenda: false, agenda, isNarrow: true };
  const costs: Record<Panel, number> = { sidebar: 264 - COLLAPSED, agenda: agenda + GAP };
  const shown: Panel[] = [];
  let main = width - COLLAPSED - GAP;
  const canShowAgenda = main - costs.agenda >= SMALLEST_MAIN;
  for (const panel of open.toReversed()) {
    if (main - costs[panel] < SMALLEST_MAIN) continue;
    main -= costs[panel];
    shown.push(panel);
  }
  return { shown, canShowAgenda, agenda, isNarrow: main < ROOMY_MAIN };
}

function currentLayout(): Layout {
  return layoutOf(window.innerWidth, usePanels.getState().open);
}

function subscribe(changed: () => void) {
  const unsubscribe = usePanels.subscribe(changed);
  window.addEventListener("resize", changed);
  return () => {
    unsubscribe();
    window.removeEventListener("resize", changed);
  };
}

export function useLayout<T extends boolean | number>(select: (layout: Layout) => T): T {
  return useSyncExternalStore(subscribe, () => select(currentLayout()));
}

export function usePanel(panel: Panel): boolean {
  return useLayout(({ shown }) => shown.includes(panel));
}

export function togglePanel(panel: Panel) {
  const wasShown = currentLayout().shown.includes(panel);
  usePanels.setState(({ open }) => {
    const others = open.filter((other) => other !== panel);
    return { open: wasShown ? others : [...others, panel] };
  });
}
