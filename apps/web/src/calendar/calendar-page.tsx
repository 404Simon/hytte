import { useState } from "react";

import { EventSheet } from "../event/event-sheet";
import { DESKTOP, useMedia, WIDE } from "../ui/use-media";
import { AgendaView } from "./agenda-view";
import { CalendarHeader } from "./calendar-header";
import { CompactMonth } from "./compact-month";
import { MonthView } from "./month-view";
import { useCalendar } from "./use-calendar";
import { useShortcuts } from "./use-shortcuts";
import { WeekView } from "./week-view";

export function CalendarPage() {
  useShortcuts();
  const wide = useMedia(WIDE);
  const [dock, setDock] = useState<HTMLElement | null>(null);
  return (
    <div className="flex h-full">
      <main className="flex min-w-0 flex-1 flex-col">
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
