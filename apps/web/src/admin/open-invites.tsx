import { useState } from "react";

import { api, required } from "../api/client";
import { change } from "../copy/sync";
import { useRemote } from "../copy/use-remote";
import { InviteRow } from "../project/invite-row";
import { fill, useTexts } from "../texts";
import { localMoment } from "../time/clock";
import { useFormat } from "../time/format";
import { Button } from "../ui/button";
import { ErrorText } from "../ui/error-text";
import { Section } from "../ui/page";
import { CreateInvite } from "./create-invite";

const SECOND = 1000;
const loadInvites = () => required(api.GET("/invites"));

export function OpenInvites() {
  const { admin: texts } = useTexts();
  const { longDay } = useFormat();
  const { data: invites = [], error } = useRemote(loadInvites);
  const [creating, setCreating] = useState(false);

  return (
    <Section
      title={texts.openInvites}
      action={
        <Button look="quiet" onClick={() => setCreating(true)}>
          {texts.invite}
        </Button>
      }
    >
      <ErrorText>{error}</ErrorText>
      <ul className="grid gap-4">
        {invites.map(({ id, email, expiresAt }) => (
          <InviteRow
            key={id}
            name={email ?? texts.linkInvite}
            detail={fill(texts.until, { day: longDay(localMoment(expiresAt * SECOND)) })}
            revoke={() => change(api.DELETE("/invites/{id}", { params: { path: { id } } }))}
          />
        ))}
      </ul>
      <CreateInvite open={creating} onClose={() => setCreating(false)} />
    </Section>
  );
}
