import { Link } from "@tanstack/react-router";

import { useSortedProjects } from "../project/use-sorted-projects";
import { useProjectName } from "../project/use-project-name";
import { fill, useTexts } from "../texts";
import { stopEditing } from "./use-editor";

export function NoCalendar() {
  const { editor } = useTexts();
  const name = useProjectName();
  const project = useSortedProjects().find(({ role }) => role !== "viewer");
  return (
    <>
      <p className="mb-5 text-soft">{editor.noCalendar}</p>
      {project && (
        <Link
          to="/projects/$id"
          params={{ id: project.id }}
          onClick={stopEditing}
          className="flex h-12 items-center justify-center rounded-full bg-accent px-5 font-bold text-on-accent"
        >
          {fill(editor.openProject, { project: name(project) })}
        </Link>
      )}
    </>
  );
}
