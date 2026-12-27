import type { ReactNode } from "react";

import { api, required } from "../api/client";
import { change } from "../copy/sync";
import { useRemote } from "../copy/use-remote";
import { RETURN_PATH } from "../google/connect";
import { fill, useTexts } from "../texts";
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
  return (
    <Section title={texts.title}>
      <ErrorText>{error}</ErrorText>
      <p className="mb-4 wrap-anywhere text-soft">
        {client?.clientId == null
          ? texts.text
          : fill(texts.configured, { client: client.clientId })}
      </p>
      {client !== undefined && <Guide open={client.clientId == null} />}
      <Form submit={save} label={common.save} done={texts.saved}>
        <Field label={texts.clientId} name="clientId" autoComplete="off" required />
        <Field
          label={texts.clientSecret}
          name="clientSecret"
          type="password"
          autoComplete="off"
          required
        />
      </Form>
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
    <details open={open} className="mb-6">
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
