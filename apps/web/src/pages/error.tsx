import { useRouter } from "@tanstack/react-router";

import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { explain } from "../ui/use-action";
import { Welcome } from "../ui/welcome";

export function ErrorPage({ error }: { error: unknown }) {
  const texts = useTexts();
  const router = useRouter();
  return (
    <Welcome title={texts.errors.title}>
      <p className="mb-6 text-soft">{explain(error, {}, texts)}</p>
      <Button onClick={() => void router.invalidate()}>{texts.errors.retry}</Button>
    </Welcome>
  );
}
