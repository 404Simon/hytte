import { Navigate } from "@tanstack/react-router";

import { ManageProject } from "../project/manage-project";
import { MemberList } from "../project/member-list";
import { ErrorText } from "../ui/error-text";
import { Page } from "../ui/page";
import { useSharedProjects } from "./use-shared-projects";

export function AdminProjectPage({ id }: { id: string }) {
  const { data: projects, error } = useSharedProjects();
  if (projects === undefined) return <ErrorText>{error}</ErrorText>;
  const project = projects.find((known: { id: string }) => known.id === id);
  if (project === undefined) return <Navigate to="/admin" replace />;
  return (
    <Page title={project.name}>
      <MemberList projectId={project.id} projectName={project.name} manages />
      <ManageProject id={project.id} name={project.name} />
    </Page>
  );
}
