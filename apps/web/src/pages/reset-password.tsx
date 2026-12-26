import { useLocation, useNavigate } from "@tanstack/react-router";

import { api } from "../api/client";
import { signedIn } from "../session";
import { useTexts } from "../texts";
import { Form, text } from "../ui/form";
import { NewPasswordField } from "../ui/new-password";
import { Welcome } from "../ui/welcome";

export function ResetPasswordPage() {
  const { account, resetPassword } = useTexts();
  const token = useLocation({ select: ({ hash }) => hash });
  const navigate = useNavigate();

  async function reset(values: FormData) {
    const { data } = await api.POST("/auth/password/reset", {
      body: { token, newPassword: text(values, "newPassword") },
    });
    signedIn(data?.user);
    await navigate({ to: "/" });
  }

  return (
    <Welcome title={resetPassword.title}>
      <Form submit={reset} messages={{ 404: resetPassword.expired }} label={account.savePassword}>
        <NewPasswordField label={account.newPassword} />
      </Form>
    </Welcome>
  );
}
