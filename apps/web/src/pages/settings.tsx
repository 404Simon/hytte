import { Link } from "@tanstack/react-router";
import { ChevronRight } from "lucide-react";

import { api } from "../api/client";
import { change } from "../copy/sync";
import { GoogleAccounts } from "../google/google-accounts";
import { ProjectLinks } from "../project/project-links";
import { DeviceReminders } from "../reminder/device-reminders";
import { Subscriptions } from "../subscription/subscriptions";
import { logOut, type User } from "../session";
import { type Language, useTexts } from "../texts";
import { useTheme } from "../theme";
import { Button } from "../ui/button";
import { Choice } from "../ui/choice";
import { ErrorText } from "../ui/error-text";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { NewPasswordField } from "../ui/new-password";
import { Column, Page, Section } from "../ui/page";
import { ROW } from "../ui/row";
import { useAction } from "../ui/use-action";

const LANGUAGES: Record<Language, string> = { de: "Deutsch", en: "English" };

function changeLanguage(language: Language) {
  return change(api.PATCH("/auth/me", { body: { language } }));
}

interface Props {
  user: User;
  googleAccount: string | undefined;
}

export function SettingsPage({ user, googleAccount }: Props) {
  const { account, admin, projects, settings } = useTexts();
  const { theme } = useTheme();
  const { run, pending, error } = useAction();

  return (
    <Page title={settings.title}>
      <Column>
        <div className="flex items-center justify-between gap-4">
          <div className="min-w-0">
            <p className="truncate text-lg font-bold">{user.name}</p>
            <p className="truncate text-soft">{user.email}</p>
          </div>
          <Button look="quiet" disabled={pending} onClick={() => run(logOut)}>
            {account.logOut}
          </Button>
        </div>
        <div className="grid gap-5">
          <Choice
            label={settings.language}
            options={LANGUAGES}
            value={user.language}
            onChange={(language) => run(() => changeLanguage(language))}
          />
          <Choice
            label={settings.appearance}
            options={settings.themes}
            value={theme}
            onChange={(next) => useTheme.setState({ theme: next })}
          />
          <ErrorText>{error}</ErrorText>
        </div>
      </Column>
      <Column>
        <Section title={projects.title}>
          <ProjectLinks />
        </Section>
        <DeviceReminders />
        <GoogleAccounts openId={googleAccount} />
        <Subscriptions />
        {user.role === "admin" && (
          <Section title={admin.title}>
            <Link to="/admin" className={ROW}>
              {admin.open}
              <ChevronRight size={18} />
            </Link>
          </Section>
        )}
        <Section title={settings.changePassword}>
          <ChangePasswordForm />
        </Section>
      </Column>
    </Page>
  );
}

function changePassword(values: FormData) {
  return api.POST("/auth/password", {
    body: {
      currentPassword: text(values, "currentPassword"),
      newPassword: text(values, "newPassword"),
    },
  });
}

function ChangePasswordForm() {
  const { account, settings } = useTexts();
  return (
    <Form
      submit={changePassword}
      messages={{ 403: settings.wrongPassword }}
      label={account.savePassword}
      done={settings.passwordChanged}
    >
      <Field
        label={settings.currentPassword}
        name="currentPassword"
        type="password"
        autoComplete="current-password"
        required
      />
      <NewPasswordField label={account.newPassword} />
    </Form>
  );
}
