import { useCallback, useRef, useState } from "react";

import { api, required, type Schemas } from "../api/client";
import type { SubscriptionId } from "../api/schema";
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
  const load = useCallback(
    () =>
      required(api.GET("/google/accounts/{id}/calendars", { params: { path: { id: accountId } } })),
    [accountId],
  );
  const { data: calendars, error } = useRemote(load);

  return (
    <fieldset className="grid gap-3">
      <legend className="mb-3 text-soft">{texts.choose}</legend>
      {calendars?.map((calendar) => (
        <CalendarToggle key={calendar.id} accountId={accountId} calendar={calendar} />
      ))}
      <ErrorText>{error}</ErrorText>
    </fieldset>
  );
}

interface CalendarToggleProps {
  accountId: Account["id"];
  calendar: Schemas["GoogleCalendar"];
}

function CalendarToggle({ accountId, calendar }: CalendarToggleProps) {
  const { google: texts } = useTexts();
  const { run, pending, error } = useAction({ 502: texts.failed });
  const [shown, setShown] = useState<boolean>();
  const wanted = useRef(false);
  const subscriptionId = useRef(calendar.subscriptionId);

  async function settle() {
    try {
      while (wanted.current !== (subscriptionId.current != null)) {
        subscriptionId.current =
          subscriptionId.current == null
            ? await subscribe(accountId, calendar.id)
            : await unsubscribe(subscriptionId.current);
      }
    } catch (failure) {
      setShown(subscriptionId.current != null);
      throw failure;
    }
  }

  function show(next: boolean) {
    wanted.current = next;
    setShown(next);
    if (!pending) run(settle);
  }

  return (
    <>
      <Toggle
        label={calendar.name}
        checked={shown ?? calendar.subscriptionId != null}
        onChange={show}
      />
      <ErrorText>{error}</ErrorText>
    </>
  );
}

async function subscribe(accountId: Account["id"], calendarId: string) {
  const request = api.POST("/google/accounts/{id}/calendars", {
    params: { path: { id: accountId } },
    body: { calendarId },
  });
  const { id } = await change(required(request));
  return id;
}

async function unsubscribe(id: SubscriptionId) {
  await change(api.DELETE("/subscriptions/{id}", { params: { path: { id } } }));
  return null;
}
