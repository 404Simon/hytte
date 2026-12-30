import { type FormEvent, useState } from "react";

import type { CalendarId, ProjectId } from "../api/schema";
import type { Occurrence } from "../calendar/occurrences";
import type { Project } from "../copy/copy";
import { useTexts } from "../texts";
import { dayOf } from "../time/moments";
import { Button } from "../ui/button";
import { ErrorText } from "../ui/error-text";
import { Field, TextArea } from "../ui/field";
import { useAction } from "../ui/use-action";
import { AudienceFields } from "./audience-fields";
import { CalendarField } from "./calendar-field";
import { addGuest, differs, type Draft } from "./draft";
import { InviteFields } from "./invite-fields";
import { RepeatFields } from "./repeat-fields";
import { scopesFor } from "./save";
import type { Scope } from "./scope";
import { ScopeButtons } from "./scope-buttons";
import { SentenceField } from "./sentence-field";
import { TimeFields } from "./time-fields";
import { stopEditing } from "./use-editor";

const EVERYONE = { kind: "everyone" } as const;

interface Props {
  initial: Draft;
  projects: Project[];
  occurrence?: Occurrence;
  imported?: boolean;
  onSkip?: (() => void) | undefined;
  onSave: (draft: Draft, scope: Scope) => Promise<void>;
}

export function EventForm({
  initial,
  projects,
  occurrence,
  imported = false,
  onSkip,
  onSave,
}: Props) {
  const { common, editor, imports } = useTexts();
  const { run, pending, error } = useAction({ 409: editor.cannotMove, 422: editor.invalid });
  const [draft, setDraft] = useState(initial);
  const [choosing, setChoosing] = useState(false);
  const change = (part: Partial<Draft>) => setDraft((current) => ({ ...current, ...part }));
  const project = projects.find(({ calendars }) =>
    calendars.some(({ id }) => id === draft.calendarId),
  );
  const calendar = project?.calendars.find(({ id }) => id === draft.calendarId);
  const invitesByEmail = calendar?.subscription != null;
  const { guests, newGuest, videoCall } = initial;
  const finished = invitesByEmail ? addGuest(draft) : { ...draft, guests, newGuest, videoCall };

  function moveToCalendar(calendarId: CalendarId, projectId: ProjectId) {
    const audience = projectId === project?.id ? draft.audience : EVERYONE;
    change({ calendarId, audience });
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    if (occurrence && !differs(initial, finished)) return stopEditing();
    if (occurrence?.event.schedule.repeat) return setChoosing(true);
    run(() => onSave(finished, "all"));
  }

  if (occurrence && choosing) {
    return (
      <>
        <p className="mb-4 text-soft">{editor.whichOnes}</p>
        <ScopeButtons
          scopes={scopesFor(occurrence, initial, finished)}
          disabled={pending}
          onChoose={(scope) => run(() => onSave(finished, scope))}
        />
        <ErrorText>{error}</ErrorText>
        <Button look="quiet" onClick={() => setChoosing(false)} className="mt-6 w-full">
          {common.back}
        </Button>
      </>
    );
  }

  return (
    <form onSubmit={submit} className="grid gap-x-10 gap-y-5 desktop:grid-cols-2">
      <div className="desktop:col-span-2">
        {occurrence || imported ? (
          <Field
            label={editor.title}
            value={draft.title}
            onChange={({ target }) => change({ title: target.value })}
            required
          />
        ) : (
          <SentenceField draft={draft} day={dayOf(initial.start)} onChange={setDraft} />
        )}
      </div>
      <div className="grid content-start gap-5">
        <CalendarField projects={projects} value={draft.calendarId} onChange={moveToCalendar} />
        <TimeFields draft={draft} onChange={setDraft} />
        <RepeatFields
          value={draft.repeat}
          firstDay={dayOf(draft.start)}
          onChange={(repeat) => change({ repeat })}
        />
      </div>
      <div className="grid content-start gap-5">
        <Field
          label={editor.location}
          value={draft.location}
          onChange={({ target }) => change({ location: target.value })}
        />
        <TextArea
          label={editor.description}
          value={draft.description}
          onChange={({ target }) => change({ description: target.value })}
        />
        {project?.kind === "shared" && (
          <AudienceFields
            projectId={project.id}
            value={draft.audience}
            onChange={(audience) => change({ audience })}
          />
        )}
        {invitesByEmail && <InviteFields draft={draft} onChange={setDraft} />}
      </div>
      <ErrorText>{error}</ErrorText>
      <div className="sticky -bottom-7 -mb-7 grid grid-cols-2 gap-3 bg-popup pt-2 pb-7 desktop:col-span-2">
        <Button look="quiet" onClick={onSkip ?? stopEditing} className="h-12">
          {onSkip ? imports.skip : common.cancel}
        </Button>
        <Button type="submit" disabled={pending} className="h-12">
          {occurrence ? common.save : editor.add}
        </Button>
      </div>
    </form>
  );
}
