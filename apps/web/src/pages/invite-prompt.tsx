import { useRouter } from "@tanstack/react-router";
import { useState } from "react";

import { api, type Schemas } from "../api/client";
import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { invitation } from "../ui/invitation";
import { useAction } from "../ui/use-action";

type ReceivedInvite = Schemas["ReceivedInvite"];

export function InvitePrompt({ invites }: { invites: ReceivedInvite[] }) {
  const texts = useTexts();
  const router = useRouter();
  const { run, pending, error } = useAction();
  const [postponed, setPostponed] = useState(false);
  const [invite] = invites;
  if (invite === undefined) return null;
  const params = { path: { id: invite.id } };

  function answer(send: () => Promise<unknown>) {
    run(async () => {
      await send();
      await router.invalidate();
    });
  }

  return (
    <Dialog open={!postponed} onClose={() => setPostponed(true)} title={invitation(invite, texts)}>
      <ErrorText>{error}</ErrorText>
      <div className="mt-2 grid grid-cols-2 gap-3">
        <Button
          look="quiet"
          disabled={pending}
          onClick={() => answer(() => api.POST("/project-invites/{id}/decline", { params }))}
        >
          {texts.invites.decline}
        </Button>
        <Button
          disabled={pending}
          onClick={() => answer(() => api.POST("/project-invites/{id}/accept", { params }))}
        >
          {texts.invites.accept}
        </Button>
      </div>
    </Dialog>
  );
}
