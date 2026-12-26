import { Link } from "@tanstack/react-router";
import { ChevronRight } from "lucide-react";

import { CreateProject } from "./create-project";
import { useProjectName } from "./use-project-name";
import { useSortedProjects } from "./use-sorted-projects";

export function ProjectLinks() {
  const projects = useSortedProjects();
  const name = useProjectName();
  return (
    <div className="grid gap-2">
      {projects.map((project) => (
        <Link
          key={project.id}
          to="/projects/$id"
          params={{ id: project.id }}
          className="flex h-12 items-center justify-between rounded-2xl bg-hover px-4 font-semibold hover:brightness-105"
        >
          <span className="truncate">{name(project)}</span>
          <ChevronRight size={18} />
        </Link>
      ))}
      <CreateProject />
    </div>
  );
}
