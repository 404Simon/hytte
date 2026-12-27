import type { Project } from "../copy/copy";
import { Column, Page } from "../ui/page";
import { CalendarList } from "./calendar-list";
import { ManageProject } from "./manage-project";
import { MemberList } from "./member-list";
import { ProjectVisibility } from "./project-visibility";
import { Trash } from "./trash";
import { useProjectName } from "./use-project-name";

export function ProjectPage({ project }: { project: Project }) {
  const name = useProjectName()(project);
  const manages = project.kind === "shared" && project.role === "owner";
  return (
    <Page title={name}>
      <Column>
        <CalendarList project={project} />
        <ProjectVisibility id={project.id} />
        {manages && <ManageProject id={project.id} name={name} />}
      </Column>
      <Column>
        {project.kind === "shared" && (
          <MemberList projectId={project.id} projectName={name} manages={manages} />
        )}
        {project.role !== "viewer" && <Trash projectId={project.id} />}
      </Column>
    </Page>
  );
}
