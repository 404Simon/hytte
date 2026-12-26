import { DESKTOP, useMedia } from "../ui/use-media";
import { CalendarHeader } from "./calendar-header";
import { CompactMonth } from "./compact-month";
import { MonthView } from "./month-view";

export function CalendarPage() {
  const desktop = useMedia(DESKTOP);
  return (
    <main className="flex h-full flex-col">
      <CalendarHeader />
      {desktop ? <MonthView /> : <CompactMonth />}
    </main>
  );
}
