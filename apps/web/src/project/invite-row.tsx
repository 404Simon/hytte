import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { ErrorText } from "../ui/error-text";
import { useAction } from "../ui/use-action";
import { Person } from "./person";

interface Props {
  name: string;
  detail: string;
  revoke: () => Promise<unknown>;
}

export function InviteRow({ name, detail, revoke }: Props) {
  const { projects: texts } = useTexts();
  const { run, pending, error } = useAction();
  return (
    <Person name={name} detail={detail}>
      <Button look="quiet" disabled={pending} onClick={() => run(revoke)}>
        {texts.revoke}
      </Button>
      <ErrorText>{error}</ErrorText>
    </Person>
  );
}
