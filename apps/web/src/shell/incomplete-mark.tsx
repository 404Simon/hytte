import { useHiddenCalendars } from "../calendar/hidden-calendars";
import { listedProjects, useCopy } from "../copy/copy";
import { useTexts } from "../texts";

export function IncompleteMark() {
  const { sidebar } = useTexts();
  const copy = useCopy();
  const { hidden } = useHiddenCalendars();
  const incomplete = listedProjects(copy).some(({ calendars }) =>
    calendars.some(({ id }) => hidden.includes(id)),
  );
  if (!incomplete) return null;
  return (
    <span className="absolute top-0 right-0 size-3 rounded-full border-2 border-panel bg-accent fold:top-1 fold:right-1 fold:border-side">
      <span className="sr-only">({sidebar.incomplete})</span>
    </span>
  );
}
