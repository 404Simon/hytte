import { useCallback } from "react";

import { api, required, type Schemas } from "../api/client";
import type { ProjectId } from "../api/schema";
import { useRemote } from "../copy/use-remote";

export type Member = Schemas["Member"];
export type ProjectRole = Schemas["ProjectRole"];

export function useMembers(projectId: ProjectId) {
  return useRemote(
    useCallback(
      () => required(api.GET("/projects/{id}/members", { params: { path: { id: projectId } } })),
      [projectId],
    ),
  );
}

export function useInvites(projectId: ProjectId) {
  return useRemote(
    useCallback(
      () => required(api.GET("/projects/{id}/invites", { params: { path: { id: projectId } } })),
      [projectId],
    ),
  );
}
