import { useState } from "react";

import { api } from "../api/client";
import { useCopy } from "../copy/copy";
import { change } from "../copy/sync";
import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { invitation } from "../ui/invitation";
import { useAction } from "../ui/use-action";

export function InvitePrompt() {
  const texts = useTexts();
  const { run, pending, error } = useAction();
  const [postponed, setPostponed] = useState(false);
  const [invite] = useCopy(({ inbox }) => inbox.projectInvites);
  if (invite === undefined) return null;
  const params = { path: { id: invite.id } };

  return (
    <Dialog open={!postponed} onClose={() => setPostponed(true)} title={invitation(invite, texts)}>
      <ErrorText>{error}</ErrorText>
      <div className="mt-2 grid grid-cols-2 gap-3">
        <Button
          look="quiet"
          disabled={pending}
          onClick={() => run(() => change(api.POST("/project-invites/{id}/decline", { params })))}
        >
          {texts.invites.decline}
        </Button>
        <Button
          disabled={pending}
          onClick={() => run(() => change(api.POST("/project-invites/{id}/accept", { params })))}
        >
          {texts.invites.accept}
        </Button>
      </div>
    </Dialog>
  );
}
