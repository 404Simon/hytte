import { useState } from "react";

import { api } from "../api/client";
import type { ProjectId } from "../api/schema";
import type { Project } from "../copy/copy";
import { change } from "../copy/sync";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { ConfirmDialog } from "../ui/confirm-dialog";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { Column, Page, Section } from "../ui/page";
import { CalendarList } from "./calendar-list";
import { MemberList } from "./member-list";
import { Trash } from "./trash";
import { useProjectName } from "./use-project-name";

export function ProjectPage({ project }: { project: Project }) {
  const { projects: texts } = useTexts();
  const name = useProjectName()(project);
  const manages = project.kind === "shared" && project.role === "owner";
  return (
    <Page title={name}>
      <Column>
        <CalendarList project={project} />
        {manages && (
          <Section title={texts.manage}>
            <ManageProject id={project.id} name={name} />
          </Section>
        )}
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

function ManageProject({ id, name }: { id: ProjectId; name: string }) {
  const { common, projects: texts } = useTexts();
  const [deleting, setDeleting] = useState(false);
  const params = { path: { id } };

  function rename(values: FormData) {
    return change(api.PATCH("/projects/{id}", { params, body: { name: text(values, "name") } }));
  }

  return (
    <>
      <Form submit={rename} label={common.save} done={texts.saved}>
        <Field key={name} label={texts.rename} name="name" defaultValue={name} required />
      </Form>
      <Button look="quiet" onClick={() => setDeleting(true)} className="mt-3 w-full text-danger">
        {texts.delete}
      </Button>
      <ConfirmDialog
        open={deleting}
        onClose={() => setDeleting(false)}
        title={fill(texts.deleteTitle, { project: name })}
        text={texts.deleteText}
        confirm={texts.delete}
        onConfirm={() => change(api.DELETE("/projects/{id}", { params }))}
      />
    </>
  );
}
