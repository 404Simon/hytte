import type { Schemas } from "../api/client";
import type { UserId } from "../api/schema";
import type { Occurrence } from "../calendar/occurrences";
import type { Member } from "../project/members";

export type Answer = Schemas["Answer"];
export function invited(members: Member[], { event, date }: Occurrence): Member[] {
  const changed = event.exceptions.find((exception) => exception.date === date)?.changes.audience;
  const audience = changed ?? event.audience;
  if (audience.kind === "everyone") return members;
  return members.filter(({ id }) => audience.members.includes(id));
}

export function answerOf(userId: UserId, { event, date }: Occurrence): Answer | undefined {
  const answers = event.answers.filter((answer) => answer.userId === userId);
  const own = answers.find((answer) => answer.date === date);
  return (own ?? answers.find((answer) => answer.date == null))?.answer;
}
