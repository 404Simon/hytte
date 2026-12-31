import { clsx } from "clsx";

import { useLayout } from "../shell/panels";
import { useTexts } from "../texts";
import { Upcoming } from "./upcoming";
import { useCalendar } from "./use-calendar";

const DAYS = 14;

export function AgendaPanel({ shown, covered }: { shown: boolean; covered: boolean }) {
  const { calendar } = useTexts();
  const { day, today, view } = useCalendar();
  const isNarrow = useLayout((layout) => layout.isNarrow);
  const from = isNarrow && view === "month" ? day : today;
  return (
    <aside
      aria-label={calendar.next}
      inert={!shown || covered}
      className={clsx(
        "flex h-full flex-col rounded-3xl bg-panel transition-[visibility] duration-300",
        !shown && "invisible",
      )}
    >
      <h2 className="flex h-17 shrink-0 items-center px-5 text-sm font-bold text-soft">
        {calendar.next}
      </h2>
      <section
        key={from}
        aria-label={calendar.events}
        tabIndex={0}
        className="min-h-0 flex-1 overflow-auto rounded-3xl px-4 pb-4"
      >
        <Upcoming from={from} days={DAYS} />
      </section>
    </aside>
  );
}
