import { type ReactNode, useState } from "react";

import { api, required } from "../api/client";
import { change } from "../copy/sync";
import { useRemote } from "../copy/use-remote";
import { RETURN_PATH } from "../google/connect";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { ErrorText } from "../ui/error-text";
import { ExternalLink } from "../ui/external-link";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { LinkField } from "../ui/link-field";
import { Section } from "../ui/page";

const CONSOLE = "https://console.cloud.google.com";
const loadClient = () => required(api.GET("/admin/google"));

export function GoogleClient() {
  const { admin, common } = useTexts();
  const { google: texts } = admin;
  const { data: client, error } = useRemote(loadClient);
  const [changing, setChanging] = useState(false);
  const clientId = client?.clientId;
  const isSetUp = clientId != null;

  async function submit(values: FormData) {
    await save(values);
    setChanging(false);
  }

  return (
    <Section
      title={texts.title}
      action={
        isSetUp && (
          <Button look="quiet" onClick={() => setChanging(!changing)}>
            {changing ? common.cancel : texts.change}
          </Button>
        )
      }
    >
      <ErrorText>{error}</ErrorText>
      <p className="wrap-anywhere text-soft">
        {isSetUp ? fill(texts.configured, { client: clientId }) : texts.text}
      </p>
      {client !== undefined && (changing || !isSetUp) && (
        <>
          <Guide open={!isSetUp} />
          <Form submit={submit} label={common.save}>
            <Field label={texts.clientId} name="clientId" autoComplete="off" required />
            <Field
              label={texts.clientSecret}
              name="clientSecret"
              type="password"
              autoComplete="off"
              required
            />
          </Form>
        </>
      )}
    </Section>
  );
}

function save(values: FormData) {
  const body = {
    clientId: text(values, "clientId"),
    clientSecret: text(values, "clientSecret"),
  };
  return change(api.PUT("/admin/google", { body }));
}

function Guide({ open }: { open: boolean }) {
  const { google: texts } = useTexts().admin;
  const { steps } = texts;
  return (
    <details open={open} className="my-6">
      <summary className="cursor-pointer font-semibold">{texts.guide}</summary>
      <ol className="mt-3 mb-4 grid list-decimal gap-2 pl-5">
        <Step path="/projectcreate">{steps.project}</Step>
        <Step path="/apis/library/calendar-json.googleapis.com">{steps.api}</Step>
        <Step path="/auth/overview">{steps.consent}</Step>
        <Step path="/auth/audience">{steps.testers}</Step>
        <Step path="/auth/clients/create">{steps.client}</Step>
      </ol>
      <LinkField path={RETURN_PATH} label={texts.redirect} />
      <p className="mt-4 text-soft">{texts.warning}</p>
      <p className="mt-2 text-soft">{texts.publish}</p>
    </details>
  );
}

function Step({ path, children }: { path: string; children: ReactNode }) {
  return (
    <li>
      <ExternalLink
        href={`${CONSOLE}${path}`}
        className="font-semibold text-accent-text hover:underline"
      >
        {children}
      </ExternalLink>
    </li>
  );
}
