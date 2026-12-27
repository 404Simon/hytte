import { useCallback } from "react";

import type { Project } from "../copy/copy";
import { useTexts } from "../texts";

export function useProjectName(): (project: Project) => string {
  const { projects } = useTexts();
  return useCallback(
    (project) => (project.kind === "personal" ? projects.personal : project.name),
    [projects],
  );
}
