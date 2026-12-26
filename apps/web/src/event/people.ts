import { useCallback } from "react";

import { api, required, type Schemas } from "../api/client";
import type { ProjectId, UserId } from "../api/schema";
import type { Occurrence } from "../calendar/occurrences";
import { useRemote } from "../copy/use-remote";

export type Answer = Schemas["Answer"];
export type Member = Schemas["Member"];

export function useMembers(projectId: ProjectId) {
  return useRemote(
    useCallback(
      () => required(api.GET("/projects/{id}/members", { params: { path: { id: projectId } } })),
      [projectId],
    ),
  );
}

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
