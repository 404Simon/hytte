import { useNavigate, useSearch } from "@tanstack/react-router";
import { CalendarDays, MapPin, Pencil, Repeat, Text, Trash2 } from "lucide-react";
import { useState } from "react";

import { isEditable, type Occurrence } from "../calendar/occurrences";
import { tones } from "../calendar/tones";
import type { Place } from "../calendar/use-calendar";
import { useProjectName } from "../project/use-project-name";
import { EventReminders } from "../reminder/event-reminders";
import { useTexts } from "../texts";
import { LinkedText } from "../ui/linked-text";
import { ROUND_BUTTON, Sheet } from "../ui/sheet";
import { DeleteDialog } from "./delete-dialog";
import { useOccurrence } from "./find-occurrence";
import { ExtraRows, JoinButton } from "./extra-rows";
import { Guests } from "./guests";
import { extrasOf } from "./people";
import { useRepeatText } from "./repeat";
import { Row } from "./row";
import { startChanging } from "./use-editor";
import { When } from "./when";

export function EventSheet({ dock }: { dock: HTMLElement | undefined }) {
  const { event: id }: Place = useSearch({ strict: false });
  const occurrence = useOccurrence(id);
  const navigate = useNavigate();
  const { event: texts } = useTexts();
  const [deleting, setDeleting] = useState(false);

  function close() {
    void navigate({
      to: "/",
      search: (previous) => ({ ...previous, event: undefined }),
      replace: true,
    });
  }

  if (occurrence === undefined) return null;
  const { title, calendar } = occurrence;
  return (
    <>
      <Sheet
        onClose={close}
        dock={dock}
        title={title}
        style={tones(calendar)}
        className="calendar-color bg-linear-[var(--slab),var(--color-panel)_30rem] text-ink"
        actions={
          isEditable(occurrence) && (
            <>
              <button
                type="button"
                aria-label={texts.edit}
                onClick={() => startChanging(occurrence)}
                className={ROUND_BUTTON}
              >
                <Pencil size={20} />
              </button>
              <button
                type="button"
                aria-label={texts.delete}
                onClick={() => setDeleting(true)}
                className={ROUND_BUTTON}
              >
                <Trash2 size={20} />
              </button>
            </>
          )
        }
      >
        <Details key={occurrence.id} occurrence={occurrence} />
      </Sheet>
      <DeleteDialog
        open={deleting}
        occurrence={occurrence}
        onClose={() => setDeleting(false)}
        onDeleted={close}
      />
    </>
  );
}

function Details({ occurrence }: { occurrence: Occurrence }) {
  const projectName = useProjectName();
  const repeatText = useRepeatText();
  const { location, description, calendar, project, event } = occurrence;
  const { repeat } = event.schedule;
  const extras = extrasOf(occurrence);
  return (
    <>
      <When occurrence={occurrence} />
      {extras && <JoinButton calls={extras.calls} />}
      <Guests occurrence={occurrence} />
      <ul className="mt-7 grid gap-4">
        {location !== "" && (
          <Row icon={<MapPin size={20} />}>
            <LinkedText>{location}</LinkedText>
          </Row>
        )}
        {repeat && <Row icon={<Repeat size={20} />}>{repeatText(repeat)}</Row>}
        <EventReminders occurrence={occurrence} />
        <Row icon={<CalendarDays size={20} />}>
          {calendar.name}
          <span className="block text-sm text-soft">{projectName(project)}</span>
        </Row>
        {description !== "" && (
          <Row icon={<Text size={20} />}>
            <LinkedText>{description}</LinkedText>
          </Row>
        )}
        {extras && <ExtraRows extras={extras} />}
      </ul>
    </>
  );
}
