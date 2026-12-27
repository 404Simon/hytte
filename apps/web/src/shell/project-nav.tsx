import { type Calendar, listedProjects, type Project, type Sidebar, useCopy } from "../copy/copy";
import { arrangeSidebar } from "../copy/sidebar";
import { CreateProject } from "../project/create-project";
import { useProjectName } from "../project/use-project-name";
import { useSortedProjects } from "../project/use-sorted-projects";
import { useTexts } from "../texts";
import { toast } from "../ui/toast";
import { explain } from "../ui/use-action";
import { ProjectGroup } from "./project-group";
import { SortableList } from "./sortable-list";

export function ProjectNav() {
  const texts = useTexts();
  const nameOf = useProjectName();
  const sidebar = useCopy((copy) => copy.sidebar);
  const projects = listedProjects({ projects: useSortedProjects(), sidebar });

  function arrange(changes: Partial<Sidebar>) {
    arrangeSidebar(changes).catch((failure: unknown) =>
      toast({ text: explain(failure, {}, texts) }),
    );
  }

  return (
    <nav className="min-h-0 flex-1 space-y-4 overflow-x-hidden overflow-y-auto">
      <SortableList
        items={projects.map((project) => ({ id: project.id, name: nameOf(project) }))}
        onSort={(ids) => arrange({ projectOrder: withOrder(sidebar.projectOrder, ids) })}
      >
        {projects.map((project) => (
          <ProjectGroup
            key={project.id}
            project={project}
            name={nameOf(project)}
            onSort={(ids) => arrange({ calendarOrder: withOrder(sidebar.calendarOrder, ids) })}
          />
        ))}
      </SortableList>
      <CreateProject />
    </nav>
  );
}

function withOrder<Id extends Project["id"] | Calendar["id"]>(order: Id[], ids: Id[]): Id[] {
  return [...ids, ...order.filter((id) => !ids.includes(id))];
}
