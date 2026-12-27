import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { ErrorText } from "../ui/error-text";
import { Column, Page } from "../ui/page";
import { TextLink } from "../ui/text-link";
import { useAction } from "../ui/use-action";
import { openGoogleLogin } from "./connect";

export function ConnectGooglePage({ status }: { status: number | null }) {
  const { google: texts } = useTexts();
  const { run, pending, error } = useAction({ 502: texts.failed });
  const reasons = new Map([
    [403, texts.missingAccess],
    [502, texts.failed],
  ]);
  return (
    <Page title={texts.title}>
      <Column>
        <p>{reasons.get(status ?? 0) ?? texts.cancelled}</p>
        <div className="grid gap-3">
          <Button disabled={pending} onClick={() => run(openGoogleLogin)}>
            {texts.connect}
          </Button>
          <ErrorText>{error}</ErrorText>
          <TextLink to="/settings">{texts.toSettings}</TextLink>
        </div>
      </Column>
    </Page>
  );
}
