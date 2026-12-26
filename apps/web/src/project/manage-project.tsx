import { useState } from "react";

import { api } from "../api/client";
import type { ProjectId } from "../api/schema";
import { change } from "../copy/sync";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { ConfirmDialog } from "../ui/confirm-dialog";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { Section } from "../ui/page";

interface Props {
  id: ProjectId;
  name: string;
}

export function ManageProject({ id, name }: Props) {
  const { common, projects: texts } = useTexts();
  const [deleting, setDeleting] = useState(false);
  const params = { path: { id } };

  function rename(values: FormData) {
    return change(api.PATCH("/projects/{id}", { params, body: { name: text(values, "name") } }));
  }

  return (
    <Section title={texts.manage}>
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
    </Section>
  );
}
