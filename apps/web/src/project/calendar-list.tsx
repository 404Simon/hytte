import { Plus } from "lucide-react";
import { useState } from "react";

import { tones } from "../calendar/tones";
import type { Calendar, Project } from "../copy/copy";
import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { Section } from "../ui/page";
import { CalendarDialog } from "./calendar-dialog";

export function CalendarList({ project }: { project: Project }) {
  const { calendars: texts, projects } = useTexts();
  const [editing, setEditing] = useState<Calendar | "new" | null>(null);
  const editable = project.role !== "viewer";
  return (
    <Section
      title={texts.title}
      action={
        editable && (
          <Button look="quiet" aria-label={texts.create} onClick={() => setEditing("new")}>
            <Plus size={20} />
          </Button>
        )
      }
    >
      {project.calendars.length === 0 && <p className="text-soft">{projects.noCalendars}</p>}
      <ul className="grid gap-2">
        {project.calendars.map((calendar) => (
          <li key={calendar.id}>
            <button
              type="button"
              disabled={!editable}
              onClick={() => setEditing(calendar)}
              style={tones(calendar)}
              className="calendar-color poster w-full rounded-[17px] bg-(--slab) px-4 py-3.5 text-left text-3xl text-(--slab-ink) transition ease-out enabled:hover:brightness-105 enabled:active:scale-98"
            >
              {calendar.name}
            </button>
          </li>
        ))}
      </ul>
      <CalendarDialog
        key={editing === null || editing === "new" ? editing : editing.id}
        projectId={project.id}
        editing={editing}
        onClose={() => setEditing(null)}
      />
    </Section>
  );
}
