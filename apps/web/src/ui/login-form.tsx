import { api } from "../api/client";
import { signedIn } from "../session";
import { useTexts } from "../texts";
import { Field } from "./field";
import { Form, text } from "./form";

async function logIn(values: FormData) {
  const { data } = await api.POST("/auth/login", {
    body: { email: text(values, "email"), password: text(values, "password") },
  });
  signedIn(data?.user);
}

export function LoginForm({ email }: { email?: string | undefined }) {
  const { account, login } = useTexts();
  return (
    <Form submit={logIn} messages={{ 401: login.wrong }} label={login.submit}>
      <Field
        label={account.email}
        name="email"
        type="email"
        defaultValue={email}
        autoComplete="username"
        required
      />
      <Field
        label={account.password}
        name="password"
        type="password"
        autoComplete="current-password"
        required
      />
    </Form>
  );
}
