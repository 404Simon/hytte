import { useState } from "react";

import { api, ApiError, type Schemas } from "../api/client";
import { startSession } from "../session";
import { useLanguage, useTexts } from "../texts";
import { Button } from "../ui/button";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { invitation } from "../ui/invitation";
import { LoginForm } from "../ui/login-form";
import { NewPasswordField } from "../ui/new-password";
import { TextLink } from "../ui/text-link";
import { Welcome } from "../ui/welcome";

export type Invite = Schemas["InviteDetails"] & { token: string };

export async function findInvite(token: string): Promise<Invite | null> {
  const details = await unlessGone(api.POST("/invites/lookup", { body: { token } }));
  return details?.data ? { ...details.data, token } : null;
}

export async function claimInvite(token: string) {
  await unlessGone(api.POST("/invites/claim", { body: { token } }));
}

async function unlessGone<T>(request: Promise<T>): Promise<T | null> {
  try {
    return await request;
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) return null;
    throw error;
  }
}

export function InvitePage({ invite }: { invite: Invite | null }) {
  const texts = useTexts();
  const { invites } = texts;
  const [step, setStep] = useState<"choose" | "login" | "register">("choose");
  if (invite === null) return <ExpiredInvite />;

  const { invitedBy, projectName } = invite;
  const title = projectName == null ? invites.app : invitation({ invitedBy, projectName }, texts);

  if (step === "login") {
    return (
      <Welcome title={title}>
        <LoginForm email={invite.email ?? undefined} />
      </Welcome>
    );
  }
  if (step === "register" || projectName == null) {
    return (
      <Welcome title={title}>
        <RegisterForm invite={invite} />
      </Welcome>
    );
  }
  return (
    <Welcome title={title}>
      <div className="grid gap-3">
        <p className="text-soft">{invites.haveAccount}</p>
        <Button onClick={() => setStep("login")}>{invites.logIn}</Button>
        <p className="mt-4 text-soft">{invites.orRegister}</p>
        <Button look="quiet" onClick={() => setStep("register")}>
          {invites.register}
        </Button>
      </div>
    </Welcome>
  );
}

function RegisterForm({ invite }: { invite: Invite }) {
  const { account, invites } = useTexts();
  const language = useLanguage();

  function register(values: FormData) {
    return startSession(
      api.POST("/invites/accept", {
        body: {
          token: invite.token,
          email: text(values, "email"),
          name: text(values, "name"),
          password: text(values, "newPassword"),
          language,
        },
      }),
    );
  }

  return (
    <Form
      submit={register}
      messages={{ 404: invites.expired, 409: invites.emailTaken }}
      label={invites.register}
    >
      <Field label={account.name} name="name" autoComplete="name" required />
      <Field
        label={account.email}
        name="email"
        type="email"
        defaultValue={invite.email ?? undefined}
        readOnly={invite.email != null}
        autoComplete="username"
        required
      />
      <NewPasswordField label={account.password} />
    </Form>
  );
}

function ExpiredInvite() {
  const { invites, login } = useTexts();
  return (
    <Welcome title={invites.expired}>
      <p className="mb-4 text-soft">{invites.askAgain}</p>
      <TextLink to="/login">{login.submit}</TextLink>
    </Welcome>
  );
}
