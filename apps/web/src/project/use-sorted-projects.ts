import { type Project, useCopy } from "../copy/copy";
import { useProjectName } from "./use-project-name";

export function useSortedProjects(): Project[] {
  const projects = useCopy((copy) => copy.projects);
  const name = useProjectName();
  return projects.toSorted(
    (a, b) =>
      Number(b.kind === "personal") - Number(a.kind === "personal") ||
      name(a).localeCompare(name(b)),
  );
}
