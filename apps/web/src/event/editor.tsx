import { useNavigate } from "@tanstack/react-router";

import { api } from "../api/client";
import type { CalendarId } from "../api/schema";
import { type Occurrence, takesEvents } from "../calendar/occurrences";
import { useCalendar } from "../calendar/use-calendar";
import { listedProjects, type Project, useCopy } from "../copy/copy";
import { change } from "../copy/sync";
import { useSortedProjects } from "../project/use-sorted-projects";
import { fill, useTexts } from "../texts";
import { useNow } from "../time/clock";
import type { Day } from "../time/days";
import { dayOf, type Moment } from "../time/moments";
import { Dialog } from "../ui/dialog";
import { toast } from "../ui/toast";
import type { Import } from "../wasm/hytte_wasm";
import { type Draft, draftOf, importedDraft, newDraft, nextHour } from "./draft";
import { EventForm } from "./event-form";
import { NoCalendar } from "./no-calendar";
import { changeEvent, createEvent } from "./save";
import type { Scope } from "./scope";
import { startImporting, stopEditing, useEditor } from "./use-editor";

export function Editor() {
  const { task } = useEditor();
  const { editor } = useTexts();
  if (task === null) return null;
  return (
    <Dialog
      open
      wide
      onClose={stopEditing}
      title={task.kind === "change" ? editor.change : editor.create}
    >
      {task.kind === "create" && <CreateEvent day={task.day} start={task.start} />}
      {task.kind === "change" && <ChangeEvent occurrence={task.occurrence} />}
      {task.kind === "import" && (
        <ImportEvent key={task.index} imported={task.imported} index={task.index} />
      )}
    </Dialog>
  );
}

function useEditableProjects(): Project[] {
  return useSortedProjects().map((project) => ({
    ...project,
    calendars: project.calendars.filter((calendar) => takesEvents(project, calendar)),
  }));
}

function CreateEvent({ day, start }: { day: Day; start: Moment | undefined }) {
  const now = useNow();
  return (
    <NewEvent
      draftIn={(calendar) => newDraft(start ?? nextHour(day, now), start === undefined, calendar)}
      onDone={stopEditing}
    />
  );
}

function ImportEvent({ imported, index }: { imported: Import; index: number }) {
  const { imports } = useTexts();
  const { events, isComplete } = imported;
  const event = events[index];
  if (event === undefined) return null;
  const skip = index + 1 < events.length ? () => startImporting(imported, index + 1) : undefined;
  return (
    <>
      {events.length > 1 && (
        <p className="mb-5 text-soft">
          {fill(imports.position, { position: String(index + 1), count: String(events.length) })}
        </p>
      )}
      {!isComplete && <p className="mb-5 text-soft">{imports.incomplete}</p>}
      <NewEvent
        imported
        draftIn={(calendar) => importedDraft(event, calendar)}
        onSkip={skip}
        onDone={skip ?? stopEditing}
      />
    </>
  );
}

interface NewEventProps {
  draftIn: (calendar: CalendarId) => Draft;
  imported?: boolean;
  onSkip?: (() => void) | undefined;
  onDone: () => void;
}

function NewEvent({ draftIn, imported = false, onSkip, onDone }: NewEventProps) {
  const { editor } = useTexts();
  const { show } = useCalendar();
  const projects = useEditableProjects();
  const calendars = projects.flatMap((project) => project.calendars);
  const sidebar = useCopy((copy) => copy.sidebar);
  const [first = calendars[0]] = listedProjects({ projects, sidebar }).flatMap(
    (project) => project.calendars,
  );
  if (first === undefined) return <NoCalendar />;

  async function save(draft: Draft) {
    const id = await createEvent(draft);
    onDone();
    show(dayOf(draft.start));
    const calendar = calendars.find((known) => known.id === draft.calendarId);
    toast({
      text: fill(editor.created, { calendar: calendar?.name ?? "" }),
      undo: () => change(api.DELETE("/events/{id}", { params: { path: { id } } })),
    });
  }

  return (
    <EventForm
      initial={draftIn(first.id)}
      projects={projects}
      imported={imported}
      onSkip={onSkip}
      onSave={save}
    />
  );
}

function ChangeEvent({ occurrence }: { occurrence: Occurrence }) {
  const { editor } = useTexts();
  const navigate = useNavigate();
  const { calendar } = occurrence;
  const projects = useEditableProjects().map((project) => ({
    ...project,
    calendars: project.calendars.filter(
      ({ id, subscription }) =>
        id === calendar.id || subscription == null || subscription.id !== calendar.subscription?.id,
    ),
  }));
  const before = draftOf(occurrence);

  async function save(after: Draft, scope: Scope) {
    const event = await changeEvent(occurrence, before, after, scope);
    stopEditing();
    await navigate({ to: "/", search: (place) => ({ ...place, event }), replace: true });
    toast({ text: editor.changed });
  }

  return <EventForm initial={before} projects={projects} occurrence={occurrence} onSave={save} />;
}
