import type { ReactNode } from "react";

import { api } from "../api/client";
import type { UserId } from "../api/schema";
import type { Occurrence } from "../calendar/occurrences";
import { change } from "../copy/sync";
import { type Member, useMembers } from "../project/members";
import { useSession } from "../session";
import { useTexts } from "../texts";
import { ErrorText } from "../ui/error-text";
import { useAction } from "../ui/use-action";
import { type Answer, answerOf, invited } from "./people";

const ANSWERS: Answer[] = ["yes", "maybe", "no"];

export function Guests({ occurrence }: { occurrence: Occurrence }) {
  const { event: texts } = useTexts();
  const userId = useSession(({ user }) => user?.id);
  const { data: members = [], error } = useMembers(occurrence.project.id);
  const guests = invited(members, occurrence);
  if (error !== undefined) return <ErrorText>{error}</ErrorText>;
  if (members.length < 2) return null;
  return (
    <>
      {userId !== undefined && guests.some(({ id }) => id === userId) && (
        <AnswerButtons occurrence={occurrence} userId={userId} />
      )}
      <h3 className="mt-7 mb-2.5 text-sm font-bold text-soft">{texts.guests}</h3>
      <ul className="grid gap-2.5">
        {guests.map((member) => (
          <Guest key={member.id} member={member}>
            {texts.answered[answerOf(member.id, occurrence) ?? "none"]}
          </Guest>
        ))}
      </ul>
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

function AnswerButtons({ occurrence, userId }: { occurrence: Occurrence; userId: UserId }) {
  const { event: texts } = useTexts();
  const { run, pending, error } = useAction();
  const current = answerOf(userId, occurrence);
  return (
    <>
      <div className="mt-6 flex gap-2">
        {ANSWERS.map((answer) => (
          <button
            key={answer}
            type="button"
            disabled={pending}
            aria-pressed={answer === current}
            onClick={() => run(() => give(answer, occurrence))}
            className="h-11 flex-1 rounded-full bg-panel/55 font-bold transition ease-out active:scale-97 aria-pressed:bg-(--slab-ink) aria-pressed:text-(--slab)"
          >
            {texts.answers[answer]}
          </button>
        ))}
      </div>
      <ErrorText>{error}</ErrorText>
    </>
  );
}

function give(answer: Answer, { event, date }: Occurrence) {
  const body = { answer };
  const { id } = event;
  return change(
    event.schedule.repeat
      ? api.PUT("/events/{id}/occurrences/{date}/answer", { params: { path: { id, date } }, body })
      : api.PUT("/events/{id}/answer", { params: { path: { id } }, body }),
  );
}
