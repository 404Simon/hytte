import { useRef, useState } from "react";

import { EventSheet } from "../event/event-sheet";
import { DESKTOP, useMedia, WIDE } from "../ui/use-media";
import { AgendaView } from "./agenda-view";
import { CalendarHeader } from "./calendar-header";
import { CompactMonth } from "./compact-month";
import { MonthView } from "./month-view";
import { useCalendar } from "./use-calendar";
import { useSlide } from "./use-slide";
import { useShortcuts } from "./use-shortcuts";
import { useSwipe } from "./use-swipe";
import { WeekView } from "./week-view";

export function CalendarPage() {
  useShortcuts();
  const wide = useMedia(WIDE);
  const main = useRef<HTMLElement>(null);
  const { view, first, step } = useCalendar();
  useSlide(main, view, first);
  useSwipe(main, (direction) => {
    if (view !== "agenda") step(direction);
  });
  const [dock, setDock] = useState<HTMLElement | null>(null);
  return (
    <div className="flex h-full bg-side">
      <main
        ref={main}
        className="flex min-w-0 flex-1 touch-pan-y touch-pinch-zoom flex-col overflow-x-hidden overflow-y-auto overscroll-x-none bg-panel fold:rounded-3xl"
      >
        <CalendarHeader />
        <CurrentView />
      </main>
      {wide && <div ref={setDock} />}
      {(!wide || dock !== null) && <EventSheet dock={dock ?? undefined} />}
    </div>
  );
}

function CurrentView() {
  const { view } = useCalendar();
  const desktop = useMedia(DESKTOP);
  switch (view) {
    case "month":
      return desktop ? <MonthView /> : <CompactMonth />;
    case "week":
      return <WeekView />;
    case "agenda":
      return <AgendaView />;
  }
}
