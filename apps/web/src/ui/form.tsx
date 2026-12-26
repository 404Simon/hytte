import { type FormEvent, type ReactNode, useState } from "react";

import { Button } from "./button";
import { ErrorText } from "./error-text";
import { type Messages, useAction } from "./use-action";

interface Props {
  submit: (values: FormData) => Promise<unknown>;
  messages?: Messages;
  label: string;
  done?: string;
  children: ReactNode;
}

export function Form({ submit, messages, label, done, children }: Props) {
  const { run, pending, error } = useAction(messages);
  const [finished, setFinished] = useState(false);

  function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    setFinished(false);
    run(async () => {
      await submit(new FormData(form));
      form.reset();
      setFinished(true);
    });
  }

  return (
    <form onSubmit={onSubmit} className="grid gap-4">
      {children}
      <ErrorText>{error}</ErrorText>
      {finished && done !== undefined && <output className="font-semibold">{done}</output>}
      <Button type="submit" disabled={pending} className="mt-2 h-12">
        {label}
      </Button>
    </form>
  );
}

export function text(values: FormData, name: string): string {
  const value = values.get(name);
  return typeof value === "string" ? value : "";
}
