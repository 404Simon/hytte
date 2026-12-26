import { Link } from "@tanstack/react-router";
import { ChevronRight } from "lucide-react";

import { ROW } from "../ui/row";
import { CreateProject } from "./create-project";
import { useProjectName } from "./use-project-name";
import { useSortedProjects } from "./use-sorted-projects";

export function ProjectLinks() {
  const projects = useSortedProjects();
  const name = useProjectName();
  return (
    <div className="grid gap-2">
      {projects.map((project) => (
        <Link key={project.id} to="/projects/$id" params={{ id: project.id }} className={ROW}>
          <span className="truncate">{name(project)}</span>
          <ChevronRight size={18} />
        </Link>
      ))}
      <CreateProject />
    </div>
  );
}
