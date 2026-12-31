import { clsx } from "clsx";
import { useRef, useState } from "react";

import { EventSheet } from "../event/event-sheet";
import { useOccurrence } from "../event/find-occurrence";
import { PanelButton } from "../shell/panel-button";
import { useLayout, usePanel } from "../shell/panels";
import { useTexts } from "../texts";
import { useMedia, WIDE } from "../ui/use-media";
import { AgendaPanel } from "./agenda-panel";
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
  const { calendar } = useTexts();
  const main = useRef<HTMLElement>(null);
  const { view, first, step, openEvent } = useCalendar();
  useSlide(main, view, first);
  useSwipe(main, (direction) => {
    if (view !== "agenda") step(direction);
  });
  const [dock, setDock] = useState<HTMLElement | null>(null);
  const wide = useMedia(WIDE);
  const width = useLayout(({ agenda }) => agenda);
  const canShowAgenda = useLayout((layout) => layout.canShowAgenda) && view !== "agenda";
  const agendaShown = usePanel("agenda") && view !== "agenda";
  const docks = wide || agendaShown;
  const docked = useOccurrence(openEvent) !== undefined && docks;
  const sideOpen = agendaShown || docked;
  const hasToggle = canShowAgenda && !docked;
  return (
    <div className="relative flex h-full bg-side">
      <main
        ref={main}
        data-docked={docked || undefined}
        className="@container flex min-w-0 flex-1 touch-pan-y touch-pinch-zoom flex-col overflow-x-hidden overflow-y-auto overscroll-x-none bg-panel fold:rounded-3xl"
      >
        <CalendarHeader leavesCorner={hasToggle && !sideOpen} />
        <CurrentView />
      </main>
      <div
        style={{ width: sideOpen ? width + 8 : 0 }}
        className="relative shrink-0 overflow-clip transition-[width] duration-300 ease-out"
      >
        <div style={{ width }} className="absolute inset-y-0 left-2">
          {canShowAgenda && <AgendaPanel shown={agendaShown} covered={docked} />}
          <div ref={setDock} className="absolute inset-0 empty:hidden" />
        </div>
      </div>
      {hasToggle && (
        <PanelButton
          panel="agenda"
          label={calendar.next}
          className={clsx(
            "absolute top-3.5 right-4 z-2",
            agendaShown ? "text-soft hover:bg-hover hover:text-ink" : "bg-panel/80 hover:bg-panel",
          )}
        />
      )}
      {dock !== null && <EventSheet dock={docks ? dock : undefined} />}
    </div>
  );
}

function CurrentView() {
  const { view } = useCalendar();
  const isNarrow = useLayout((layout) => layout.isNarrow);
  switch (view) {
    case "month":
      return isNarrow ? <CompactMonth /> : <MonthView />;
    case "week":
      return <WeekView />;
    case "agenda":
      return <AgendaView />;
  }
}
