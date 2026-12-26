import { useLocation } from "@tanstack/react-router";
import { useState } from "react";

import { useCopy } from "../copy/copy";
import { InviteAnswers } from "../inbox/invite-answers";
import { useTexts } from "../texts";
import { Dialog } from "../ui/dialog";
import { invitation } from "../ui/invitation";

export function InvitePrompt() {
  const texts = useTexts();
  const { pathname } = useLocation();
  const [postponed, setPostponed] = useState(false);
  const [invite] = useCopy(({ inbox }) => inbox.projectInvites);
  if (invite === undefined) return null;
  return (
    <Dialog
      open={!postponed && pathname !== "/inbox"}
      onClose={() => setPostponed(true)}
      title={invitation(invite, texts)}
    >
      <InviteAnswers inviteId={invite.id} />
    </Dialog>
  );
}
