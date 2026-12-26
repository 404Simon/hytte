import { useTexts } from "../texts";
import { LoginForm } from "../ui/login-form";
import { TextLink } from "../ui/text-link";
import { Welcome } from "../ui/welcome";

export function LoginPage() {
  const { login } = useTexts();
  return (
    <Welcome title={login.title}>
      <LoginForm />
      <div className="mt-4 grid">
        <TextLink to="/forgot-password">{login.forgot}</TextLink>
      </div>
    </Welcome>
  );
}
