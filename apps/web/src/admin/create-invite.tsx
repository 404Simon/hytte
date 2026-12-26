import { useState } from "react";

import { api, required } from "../api/client";
import { change } from "../copy/sync";
import { useTexts } from "../texts";
import { Dialog } from "../ui/dialog";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { LinkField } from "../ui/link-field";

interface Props {
  open: boolean;
  onClose: () => void;
}

export function CreateInvite({ open, onClose }: Props) {
  const { admin: texts } = useTexts();
  const [token, setToken] = useState<string | null>(null);

  async function create(values: FormData) {
    const email = text(values, "email");
    const body = email === "" ? {} : { email };
    const invite = await required(change(api.POST("/invites", { body })));
    setToken(invite.token);
  }

  function close() {
    setToken(null);
    onClose();
  }

  return (
    <Dialog open={open} onClose={close} title={texts.inviteTitle}>
      {token === null ? (
        <Form
          submit={create}
          messages={{ 409: texts.taken, 501: texts.mailDisabled, 502: texts.mailFailed }}
          label={texts.create}
        >
          <Field label={texts.email} hint={texts.emailHint} name="email" type="email" />
        </Form>
      ) : (
        <>
          <p className="mb-4">{texts.linkReady}</p>
          <LinkField path={`/invite#${token}`} />
        </>
      )}
    </Dialog>
  );
}
