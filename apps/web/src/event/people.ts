import { useMemo } from "react";

import type { Schemas } from "../api/client";
import type { UserId } from "../api/schema";
import type { Occurrence } from "../calendar/occurrences";
import { useCopy } from "../copy/copy";
import type { Member } from "../project/members";
import type { Day } from "../time/days";

export type Answer = Schemas["Answer"];

type Dated = Pick<Occurrence, "event" | "calendar"> & { date: Day | null };

export function askedMembers(members: Member[], { event, calendar, date }: Dated): Member[] {
  const access = calendar.subscription?.access ?? "edit";
  const asks = event.audience.kind === "chosen" || (members.length > 1 && access === "edit");
  if (!asks) return [];
  const changed = event.exceptions.find((exception) => exception.date === date)?.changes.audience;
  const audience = changed ?? event.audience;
  if (audience.kind === "everyone") return members;
  return members.filter(({ id }) => audience.members.includes(id));
}

export function extrasOf({ event, date }: Dated): Schemas["Extras"] | undefined {
  return (
    event.extras.find((extras) => extras.date === date) ??
    event.extras.find((extras) => extras.date == null)
  );
}

export function answersByEmail(members: Member[], dated: Dated): Map<string, Answer | "none"> {
  const guests = extrasOf(dated)?.guests ?? [];
  return new Map([
    ...guests.map(({ email, answer }) => [email, answer ?? "none"] as const),
    ...askedMembers(members, dated).map(
      (member) => [member.email, memberAnswer(member, dated) ?? "none"] as const,
    ),
  ]);
}

export function memberAnswer({ id, email }: Member, dated: Dated): Answer | null | undefined {
  const guest = extrasOf(dated)?.guests.find((invited) => invited.email === email);
  return answerOf(id, dated) ?? guest?.answer;
}

export function useKnownGuests(): string[] {
  const projects = useCopy((copy) => copy.projects);
  return useMemo(() => {
    const guests = projects
      .flatMap(({ events }) => events)
      .flatMap(({ extras }) => extras)
      .flatMap((extras) => extras.guests.map(({ email }) => email));
    return [...new Set(guests)].toSorted();
  }, [projects]);
}

export function answerOf(userId: UserId, { event, date }: Dated): Answer | undefined {
  const answers = event.answers.filter((answer) => answer.userId === userId);
  const own = answers.find((answer) => answer.date === date);
  return (own ?? answers.find((answer) => answer.date == null))?.answer;
}
