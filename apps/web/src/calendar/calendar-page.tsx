import { DESKTOP, useMedia } from "../ui/use-media";
import { AgendaView } from "./agenda-view";
import { CalendarHeader } from "./calendar-header";
import { CompactMonth } from "./compact-month";
import { MonthView } from "./month-view";
import { useCalendar } from "./use-calendar";
import { useShortcuts } from "./use-shortcuts";
import { WeekView } from "./week-view";

export function CalendarPage() {
  useShortcuts();
  return (
    <main className="flex h-full flex-col">
      <CalendarHeader />
      <CurrentView />
    </main>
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
