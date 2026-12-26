import { api } from "../api/client";
import type { ProjectInviteId } from "../api/schema";
import { change } from "../copy/sync";
import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { ErrorText } from "../ui/error-text";
import { useAction } from "../ui/use-action";

export function InviteAnswers({ inviteId }: { inviteId: ProjectInviteId }) {
  const { invites } = useTexts();
  const { run, pending, error } = useAction();
  const params = { path: { id: inviteId } };
  return (
    <>
      <ErrorText>{error}</ErrorText>
      <div className="mt-2 grid grid-cols-2 gap-3">
        <Button
          look="quiet"
          disabled={pending}
          onClick={() => run(() => change(api.POST("/project-invites/{id}/decline", { params })))}
        >
          {invites.decline}
        </Button>
        <Button
          disabled={pending}
          onClick={() => run(() => change(api.POST("/project-invites/{id}/accept", { params })))}
        >
          {invites.accept}
        </Button>
      </div>
    </>
  );
}
