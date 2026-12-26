import { useState } from "react";

import { ApiError, OfflineError } from "../api/client";
import { type Texts, useTexts } from "../texts";

export type Messages = Partial<Record<number, string>>;

export function useAction(messages: Messages = {}) {
  const texts = useTexts();
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();

  function run(action: () => Promise<unknown>) {
    setPending(true);
    setError(undefined);
    action()
      .catch((failure: unknown) => setError(explain(failure, messages, texts)))
      .finally(() => setPending(false));
  }

  return { run, pending, error };
}

export function explain(failure: unknown, messages: Messages, texts: Texts): string {
  if (failure instanceof OfflineError) return texts.errors.offline;
  if (!(failure instanceof ApiError)) return texts.errors.unexpected;
  if (failure.status === 429) return texts.errors.tooManyAttempts;
  return messages[failure.status] ?? texts.errors.unexpected;
}
