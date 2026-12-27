import { useNavigate } from "@tanstack/react-router";
import { ChevronRight, Plus } from "lucide-react";

import { api, required } from "../api/client";
import { useRemote } from "../copy/use-remote";
import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { ErrorText } from "../ui/error-text";
import { Section } from "../ui/page";
import { ROW } from "../ui/row";
import { useAction } from "../ui/use-action";
import { AccountDialog } from "./account-dialog";
import { openGoogleLogin } from "./connect";

const loadGoogle = () => required(api.GET("/google"));

export function GoogleAccounts({ openId }: { openId: string | undefined }) {
  const { google: texts } = useTexts();
  const { data: google, error: missing } = useRemote(loadGoogle);
  const { run, pending, error } = useAction({ 502: texts.failed });
  const navigate = useNavigate();
  const open = (id?: string) =>
    void navigate({ to: "/settings", search: id === undefined ? {} : { google: id } });

  return (
    <Section
      title={texts.title}
      action={
        google?.configured === true && (
          <Button
            look="quiet"
            aria-label={texts.connect}
            disabled={pending}
            onClick={() => run(openGoogleLogin)}
          >
            <Plus size={20} />
          </Button>
        )
      }
    >
      <ErrorText>{missing ?? error}</ErrorText>
      <p className="mb-4 text-soft">
        {google?.configured === false ? texts.notConfigured : texts.text}
      </p>
      <ul className="grid grid-cols-1 gap-2">
        {google?.accounts.map(({ id, email, expired }) => (
          <li key={id}>
            <button type="button" onClick={() => open(id)} className={`${ROW} w-full gap-3`}>
              <span className="truncate">{email}</span>
              {expired && <span className="ml-auto text-sm text-danger">{texts.expired}</span>}
              <ChevronRight size={18} className="shrink-0" />
            </button>
          </li>
        ))}
      </ul>
      <AccountDialog
        account={google?.accounts.find(({ id }) => id === openId)}
        onClose={() => open()}
      />
    </Section>
  );
}
