import { api } from "../api/client";
import { signedIn } from "../session";
import { useTexts } from "../texts";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { Welcome } from "../ui/welcome";

async function logIn(values: FormData) {
  const { data } = await api.POST("/auth/login", {
    body: { email: text(values, "email"), password: text(values, "password") },
  });
  signedIn(data?.user);
}

export function LoginPage() {
  const { login } = useTexts();
  return (
    <Welcome title={login.title}>
      <Form submit={logIn} messages={{ 401: login.wrong }} label={login.submit}>
        <Field label={login.email} name="email" type="email" autoComplete="username" required />
        <Field
          label={login.password}
          name="password"
          type="password"
          autoComplete="current-password"
          required
        />
      </Form>
    </Welcome>
  );
}
