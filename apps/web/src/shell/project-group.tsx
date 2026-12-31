import { Link } from "@tanstack/react-router";
import { ChevronRight, Eye, EyeOff } from "lucide-react";

import { setCalendarsShown, useHiddenCalendars } from "../calendar/hidden-calendars";
import type { Calendar, Project } from "../copy/copy";
import { fill, useTexts } from "../texts";
import { CalendarRow } from "./calendar-row";
import { toggleFolded, useFoldedProjects } from "./folded-projects";
import { RowButton } from "./row-button";
import { SortableList, useSortableRow } from "./sortable-list";

interface Props {
  project: Project;
  name: string;
  onSort: (calendars: Calendar["id"][]) => void;
}

export function ProjectGroup({ project, name, onSort }: Props) {
  const { id, calendars } = project;
  const { sidebar } = useTexts();
  const { row, handle } = useSortableRow({ id, name });
  const open = useFoldedProjects(({ folded }) => !folded.includes(id));
  const shown = useHiddenCalendars(({ hidden }) =>
    calendars.some((calendar) => !hidden.includes(calendar.id)),
  );
  const Visibility = shown ? Eye : EyeOff;
  const empty = calendars.length === 0;
  return (
    <section {...row} aria-label={name}>
      <div className="group/row mb-0.5 flex items-center rounded-xl hover:bg-hover has-aria-[current=page]:bg-hover">
        <button
          type="button"
          aria-label={fill(sidebar.calendarsOf, { project: name })}
          aria-expanded={open}
          disabled={empty}
          onClick={() => toggleFolded(project)}
          className="group rounded-xl px-2.5 py-2 pointer-coarse:py-4 text-faint hover:text-ink disabled:invisible"
        >
          <ChevronRight size={14} className="transition group-aria-expanded:rotate-90" />
        </button>
        <h2 className="min-w-0 flex-1 text-sm font-bold">
          <Link
            to="/projects/$id"
            params={{ id }}
            className="block truncate rounded-xl py-1.5 pointer-coarse:py-3.5 pointer-coarse:text-base"
          >
            {name}
          </Link>
        </h2>
        <RowButton
          aria-label={fill(sidebar.show, { project: name })}
          aria-pressed={shown}
          disabled={empty}
          onClick={() => setCalendarsShown(calendars, !shown)}
        >
          <Visibility size={16} />
        </RowButton>
        {handle}
      </div>
      {open && (
        <SortableList items={calendars} onSort={onSort}>
          <ul>
            {calendars.map((calendar) => (
              <CalendarRow key={calendar.id} calendar={calendar} />
            ))}
          </ul>
        </SortableList>
      )}
    </section>
  );
}
