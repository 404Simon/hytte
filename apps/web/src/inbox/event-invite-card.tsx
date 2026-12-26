import { Link } from "@tanstack/react-router";

import type { Schemas } from "../api/client";
import { occurrenceId } from "../calendar/occurrences";
import { tones } from "../calendar/tones";
import { type Calendar, useCopy } from "../copy/copy";
import { AnswerButtons } from "../event/answer-buttons";
import { useRepeatText } from "../event/repeat";
import { fill, useTexts } from "../texts";
import { useScheduleText } from "./use-schedule-text";

export function EventInviteCard({ invite }: { invite: Schemas["EventInvite"] }) {
  const { inbox } = useTexts();
  const next = useScheduleText()(invite.schedule);
  const repeatText = useRepeatText();
  const calendar = useCalendarOf(invite);
  const { eventId, title, invitedBy, schedule } = invite;
  const date = invite.date ?? null;
  return (
    <li
      style={calendar && tones(calendar)}
      className="calendar-color rounded-3xl bg-(--slab) p-5 text-(--slab-ink)"
    >
      <p className="text-sm font-semibold text-(--slab-soft)">
        {invitedBy == null ? inbox.invitedPlain : fill(inbox.invited, { name: invitedBy })}
      </p>
      <h3 className="poster text-4xl wrap-break-word">
        <Link to="/" search={{ event: occurrenceId(eventId, date ?? next.date) }}>
          {title}
        </Link>
      </h3>
      <p className="mt-1 font-semibold">{next.text}</p>
      {schedule.repeat && (
        <p className="text-sm font-semibold text-(--slab-soft)">{repeatText(schedule.repeat)}</p>
      )}
      <AnswerButtons eventId={eventId} date={date} />
    </li>
  );
}

function useCalendarOf({ projectId, eventId }: Schemas["EventInvite"]): Calendar | undefined {
  return useCopy(({ projects }) => {
    const project = projects.find(({ id }) => id === projectId);
    const event = project?.events.find(({ id }) => id === eventId);
    return project?.calendars.find(({ id }) => id === event?.calendarId);
  });
}
