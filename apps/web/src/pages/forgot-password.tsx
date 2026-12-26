import { api } from "../api/client";
import { useTexts } from "../texts";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { TextLink } from "../ui/text-link";
import { Welcome } from "../ui/welcome";

function sendLink(values: FormData) {
  return api.POST("/auth/password/forgot", { body: { email: text(values, "email") } });
}

export function ForgotPasswordPage() {
  const { account, forgotPassword, login } = useTexts();
  return (
    <Welcome title={forgotPassword.title}>
      <Form
        submit={sendLink}
        messages={{ 501: forgotPassword.mailDisabled }}
        label={forgotPassword.submit}
        done={forgotPassword.sent}
      >
        <Field label={account.email} name="email" type="email" autoComplete="username" required />
      </Form>
      <div className="mt-4 grid">
        <TextLink to="/login">{login.submit}</TextLink>
      </div>
    </Welcome>
  );
}
