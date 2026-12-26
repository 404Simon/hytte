import type { ComponentProps } from "react";

import { Button } from "./button";
import { useSubmit } from "./use-submit";

interface Props extends Omit<ComponentProps<"form">, "onSubmit"> {
  submit: Parameters<typeof useSubmit>[0];
  messages?: Parameters<typeof useSubmit>[1];
  label: string;
}

export function Form({ submit, messages, label, children, ...props }: Props) {
  const { onSubmit, pending, error } = useSubmit(submit, messages);
  return (
    <form onSubmit={onSubmit} className="grid gap-4" {...props}>
      {children}
      {error !== undefined && (
        <p role="alert" className="font-semibold text-danger">
          {error}
        </p>
      )}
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
