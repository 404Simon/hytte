import { type FormEvent, useState } from "react";

import { ApiError, OfflineError } from "../api/client";
import { type Texts, useTexts } from "../texts";

type Messages = Partial<Record<number, string>>;

export function useSubmit(submit: (values: FormData) => Promise<void>, messages: Messages = {}) {
  const texts = useTexts();
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();

  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPending(true);
    setError(undefined);
    submit(new FormData(event.currentTarget))
      .catch((failure: unknown) => setError(explain(failure, messages, texts)))
      .finally(() => setPending(false));
  }

  return { onSubmit, pending, error };
}

function explain(failure: unknown, messages: Messages, texts: Texts): string {
  if (failure instanceof OfflineError) return texts.errors.offline;
  if (!(failure instanceof ApiError)) return texts.errors.unexpected;
  if (failure.status === 429) return texts.errors.tooManyAttempts;
  return messages[failure.status] ?? texts.errors.unexpected;
}
