import { CalendarCheckbox } from "../calendar/calendar-checkbox";
import {
  setCalendarsShown,
  toggleOnlyCalendar,
  useHiddenCalendars,
} from "../calendar/hidden-calendars";
import type { Calendar } from "../copy/copy";
import { useSortableRow } from "./sortable-list";

export function CalendarRow({ calendar }: { calendar: Calendar }) {
  const { row, handle } = useSortableRow(calendar);
  const shown = useHiddenCalendars(({ hidden }) => !hidden.includes(calendar.id));
  return (
    <li {...row} className="group/row flex items-center rounded-xl hover:bg-hover">
      <div className="min-w-0 flex-1">
        <CalendarCheckbox
          calendar={calendar}
          checked={shown}
          onChange={() => setCalendarsShown([calendar], !shown)}
          onDoublePress={() => toggleOnlyCalendar(calendar)}
        />
      </div>
      {handle}
    </li>
  );
}
