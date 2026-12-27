import { useState } from "react";

import { api, required, type Schemas } from "../api/client";
import type { ProjectId } from "../api/schema";
import { change } from "../copy/sync";
import { fill, useTexts } from "../texts";
import { Dialog } from "../ui/dialog";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { LinkField } from "../ui/link-field";
import { Select } from "../ui/select";
import type { ProjectRole } from "./members";

interface Props {
  open: boolean;
  onClose: () => void;
  projectId: ProjectId;
}

export function InviteDialog({ open, onClose, projectId }: Props) {
  const { projects: texts, account } = useTexts();
  const [role, setRole] = useState<ProjectRole>("editor");
  const [created, setCreated] = useState<Schemas["CreatedProjectInvite"] | null>(null);

  async function invite(values: FormData) {
    const body = { email: text(values, "email"), role };
    const params = { path: { id: projectId } };
    setCreated(await required(change(api.POST("/projects/{id}/invites", { params, body }))));
  }

  function close() {
    setCreated(null);
    onClose();
  }

  return (
    <Dialog open={open} onClose={close} title={texts.inviteTitle}>
      {created === null ? (
        <Form
          submit={invite}
          messages={{ 403: texts.newPeopleBlocked, 409: texts.alreadyIn, 502: texts.mailFailed }}
          label={texts.invite}
        >
          <Field label={account.email} name="email" type="email" required />
          <Select label={texts.role} options={texts.roles} value={role} onChoose={setRole} />
        </Form>
      ) : (
        <>
          <p className="mb-4">
            {fill(created.token != null ? texts.linkFor : texts.inviteDone, {
              email: created.email,
            })}
          </p>
          {created.token != null && <LinkField path={`/invite#${created.token}`} />}
        </>
      )}
    </Dialog>
  );
}
