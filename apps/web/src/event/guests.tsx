import type { ReactNode } from "react";

import type { Occurrence } from "../calendar/occurrences";
import { type Member, useMembers } from "../project/members";
import { useSession } from "../session";
import { useTexts } from "../texts";
import { ErrorText } from "../ui/error-text";
import { AnswerButtons } from "./answer-buttons";
import { answerOf, invited } from "./people";

export function Guests({ occurrence }: { occurrence: Occurrence }) {
  const { event: texts } = useTexts();
  const userId = useSession(({ user }) => user?.id);
  const { data: members = [], error } = useMembers(occurrence.project.id);
  const guests = invited(members, occurrence);
  if (error !== undefined) return <ErrorText>{error}</ErrorText>;
  const { event, calendar } = occurrence;
  const access = calendar.subscription?.access ?? "edit";
  if (event.audience.kind === "everyone" && (members.length < 2 || access !== "edit")) return null;
  return (
    <>
      {userId !== undefined && guests.some(({ id }) => id === userId) && (
        <AnswerButtons
          eventId={event.id}
          date={event.schedule.repeat ? occurrence.date : null}
          current={answerOf(userId, occurrence)}
        />
      )}
      {members.length > 1 && (
        <>
          <h3 className="mt-7 mb-2.5 text-sm font-bold text-soft">{texts.guests}</h3>
          <ul className="grid gap-2.5">
            {guests.map((member) => (
              <Guest key={member.id} member={member}>
                {texts.answered[answerOf(member.id, occurrence) ?? "none"]}
              </Guest>
            ))}
          </ul>
        </>
      )}
    </>
  );
}

function Guest({ member, children }: { member: Member; children: ReactNode }) {
  return (
    <li className="flex items-center gap-3 font-semibold">
      <span className="poster grid size-8 place-items-center rounded-full bg-(--slab) text-lg text-(--slab-ink)">
        {member.name.slice(0, 1).toUpperCase()}
      </span>
      <span className="truncate">{member.name}</span>
      <span className="ml-auto text-sm text-soft">{children}</span>
    </li>
  );
}
