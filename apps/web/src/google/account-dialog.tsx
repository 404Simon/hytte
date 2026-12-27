import { useCallback, useState } from "react";

import { api, required, type Schemas } from "../api/client";
import { change } from "../copy/sync";
import { useRemote } from "../copy/use-remote";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { ConfirmDialog } from "../ui/confirm-dialog";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { Toggle } from "../ui/toggle";
import { useAction } from "../ui/use-action";
import { openGoogleLogin } from "./connect";

type Account = Schemas["GoogleAccount"];

interface Props {
  account: Account | undefined;
  onClose: () => void;
}

export function AccountDialog({ account, onClose }: Props) {
  const { google: texts } = useTexts();
  return (
    <Dialog open={account !== undefined} onClose={onClose} title={texts.title}>
      {account && <Settings key={account.id} account={account} />}
    </Dialog>
  );
}

function Settings({ account: { id, email, expired } }: { account: Account }) {
  const { google: texts } = useTexts();
  const { run, pending, error } = useAction({ 502: texts.failed });
  const [leaving, setLeaving] = useState(false);
  const params = { path: { id } };
  return (
    <div className="grid gap-5">
      <p className="truncate font-semibold">{email}</p>
      {expired ? (
        <>
          <ErrorText>{texts.expired}</ErrorText>
          <Button disabled={pending} onClick={() => run(openGoogleLogin)} className="h-12">
            {texts.renew}
          </Button>
          <ErrorText>{error}</ErrorText>
        </>
      ) : (
        <Calendars accountId={id} />
      )}
      <Button look="quiet" onClick={() => setLeaving(true)} className="h-12">
        {texts.disconnect}
      </Button>
      <ConfirmDialog
        open={leaving}
        onClose={() => setLeaving(false)}
        title={fill(texts.disconnectTitle, { email })}
        text={texts.disconnectText}
        confirm={texts.disconnect}
        onConfirm={() => change(api.DELETE("/google/accounts/{id}", { params }))}
      />
    </div>
  );
}

function Calendars({ accountId }: { accountId: Account["id"] }) {
  const { google: texts } = useTexts();
  const { run, pending, error } = useAction({ 502: texts.failed });
  const load = useCallback(
    () =>
      required(api.GET("/google/accounts/{id}/calendars", { params: { path: { id: accountId } } })),
    [accountId],
  );
  const { data: calendars, error: missing } = useRemote(load);

  function show({ id, subscriptionId }: Schemas["GoogleCalendar"]) {
    return change<unknown>(
      subscriptionId == null
        ? api.POST("/google/accounts/{id}/calendars", {
            params: { path: { id: accountId } },
            body: { calendarId: id },
          })
        : api.DELETE("/subscriptions/{id}", { params: { path: { id: subscriptionId } } }),
    );
  }

  return (
    <fieldset disabled={pending} className="grid gap-3">
      <legend className="mb-3 text-soft">{texts.choose}</legend>
      {calendars?.map((calendar) => (
        <Toggle
          key={calendar.id}
          label={calendar.name}
          checked={calendar.subscriptionId != null}
          onChange={() => run(() => show(calendar))}
        />
      ))}
      <ErrorText>{missing ?? error}</ErrorText>
    </fieldset>
  );
}
