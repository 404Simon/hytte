import { useTexts } from "../texts";
import { Field } from "./field";

export function NewPasswordField({ label }: { label: string }) {
  const { account } = useTexts();
  return (
    <Field
      label={label}
      hint={account.passwordHint}
      name="newPassword"
      type="password"
      autoComplete="new-password"
      minLength={10}
      required
    />
  );
}
