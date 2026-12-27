import { useId } from "react";

import type { CalendarId, ProjectId } from "../api/schema";
import { tones } from "../calendar/tones";
import type { Project } from "../copy/copy";
import { useProjectName } from "../project/use-project-name";
import { useTexts } from "../texts";

interface Props {
  projects: Project[];
  value: CalendarId;
  onChange: (calendarId: CalendarId, projectId: ProjectId) => void;
}

export function CalendarField({ projects, value, onChange }: Props) {
  const { editor } = useTexts();
  const projectName = useProjectName();
  const name = useId();
  return (
    <fieldset>
      <legend className="mb-1.5 text-sm font-semibold text-soft">{editor.calendar}</legend>
      <div className="flex flex-wrap gap-2">
        {projects.flatMap((project) =>
          project.calendars.map((calendar) => (
            <label
              key={calendar.id}
              title={projectName(project)}
              style={tones(calendar)}
              className="calendar-color relative flex h-10 max-w-full cursor-pointer items-center gap-2 rounded-full bg-hover px-4 font-semibold transition has-checked:bg-(--slab) has-checked:text-(--slab-ink) has-focus-visible:outline-2 has-focus-visible:outline-accent"
            >
              <input
                type="radio"
                name={name}
                checked={calendar.id === value}
                onChange={() => onChange(calendar.id, project.id)}
                className="sr-only"
              />
              <span className="size-3 shrink-0 rounded-[4px] bg-(--bar)" />
              <span className="truncate">{calendar.name}</span>
            </label>
          )),
        )}
      </div>
    </fieldset>
  );
}
