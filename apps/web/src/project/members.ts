import { useCallback } from "react";
import { useShallow } from "zustand/react/shallow";

import { api, required, type Schemas } from "../api/client";
import type { ProjectId } from "../api/schema";
import { useCopy } from "../copy/copy";
import { useRemote } from "../copy/use-remote";

export type Member = Schemas["Member"];
export type ProjectRole = Schemas["ProjectRole"];

export function useMembers(projectId: ProjectId) {
  return useRemote(useCallback(() => fetchMembers(projectId), [projectId]));
}

export function useMembersByProject() {
  const projects = useCopy(useShallow((copy) => copy.projects.map(({ id }) => id)));
  return useRemote(
    useCallback(async () => {
      const members = await Promise.all(projects.map(fetchMembers));
      return new Map(projects.map((id, index) => [id, members[index] ?? []]));
    }, [projects]),
  );
}

function fetchMembers(id: ProjectId): Promise<Member[]> {
  return required(api.GET("/projects/{id}/members", { params: { path: { id } } }));
}

export function useInvites(projectId: ProjectId) {
  return useRemote(
    useCallback(
      () => required(api.GET("/projects/{id}/invites", { params: { path: { id: projectId } } })),
      [projectId],
    ),
  );
}
