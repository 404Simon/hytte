import { type Project, useCopy } from "../copy/copy";
import { useProjectName } from "./use-project-name";

export function useSortedProjects(): Project[] {
  const { projects, sidebar } = useCopy();
  const name = useProjectName();
  const byProject = byPositionIn(sidebar.projectOrder);
  const byCalendar = byPositionIn(sidebar.calendarOrder);
  return projects
    .map((project) => ({
      ...project,
      calendars: project.calendars.toSorted(
        (a, b) => byCalendar(a, b) || a.name.localeCompare(b.name),
      ),
    }))
    .toSorted(
      (a, b) =>
        byProject(a, b) ||
        Number(b.kind === "personal") - Number(a.kind === "personal") ||
        name(a).localeCompare(name(b)),
    );
}

function byPositionIn<Id>(order: Id[]) {
  const positionOf = ({ id }: { id: Id }) =>
    order.includes(id) ? order.indexOf(id) : order.length;
  return (a: { id: Id }, b: { id: Id }) => positionOf(a) - positionOf(b);
}
