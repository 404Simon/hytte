import { useState } from "react";

import { ApiError, OfflineError } from "../api/client";
import { fill, type Texts, useTexts } from "../texts";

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
  if (failure.status === 429) {
    const minutes = Math.max(1, Math.ceil(failure.retryAfterSeconds / 60));
    return fill(texts.errors.tooManyAttempts, { minutes: String(minutes) });
  }
  if (failure.status === 507) return texts.errors.diskFull;
  return messages[failure.status] ?? texts.errors.unexpected;
}
