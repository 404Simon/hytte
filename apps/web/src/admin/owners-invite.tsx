import { api, required } from "../api/client";
import { change } from "../copy/sync";
import { useRemote } from "../copy/use-remote";
import { useTexts } from "../texts";
import { ErrorText } from "../ui/error-text";
import { Toggle } from "../ui/toggle";
import { useAction } from "../ui/use-action";

const loadSettings = () => required(api.GET("/admin/settings"));

export function OwnersInvite() {
  const { admin: texts } = useTexts();
  const { data: settings, error: missing } = useRemote(loadSettings);
  const { run, error } = useAction();
  if (settings === undefined) return <ErrorText>{missing}</ErrorText>;

  return (
    <div>
      <Toggle
        label={texts.ownersInvite}
        checked={settings.ownersInviteNewPeople}
        onChange={(allowed) => run(() => save(allowed))}
      />
      <ErrorText>{error}</ErrorText>
    </div>
  );
}

function save(ownersInviteNewPeople: boolean) {
  return change(api.PUT("/admin/settings", { body: { ownersInviteNewPeople } }));
}
