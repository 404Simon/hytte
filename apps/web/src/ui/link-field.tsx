import { useState } from "react";

import { useTexts } from "../texts";
import { Button } from "./button";
import { ErrorText } from "./error-text";
import { useAction } from "./use-action";

export function LinkField({ path, label }: { path: string; label?: string }) {
  const { common } = useTexts();
  const { run, error } = useAction();
  const [copied, setCopied] = useState(false);
  const link = `${location.origin}${path}`;

  async function copy() {
    await navigator.clipboard.writeText(link);
    setCopied(true);
  }

  return (
    <>
      <div className="flex gap-2">
        <input
          readOnly
          value={link}
          aria-label={label ?? common.link}
          onFocus={(event) => event.target.select()}
          className="h-11 min-w-0 flex-1 rounded-2xl bg-hover px-4"
        />
        <Button onClick={() => run(copy)}>{copied ? common.copied : common.copyLink}</Button>
      </div>
      <ErrorText>{error}</ErrorText>
    </>
  );
}
