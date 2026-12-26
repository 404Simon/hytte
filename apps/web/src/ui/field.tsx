import { type ComponentProps, useId } from "react";

interface Props extends ComponentProps<"input"> {
  label: string;
}

export function Field({ label, ...props }: Props) {
  const id = useId();
  return (
    <div className="grid gap-1.5">
      <label htmlFor={id} className="text-sm font-semibold text-soft">
        {label}
      </label>
      <input
        id={id}
        className="h-12 w-full rounded-2xl bg-hover px-4 text-base outline-offset-0"
        {...props}
      />
    </div>
  );
}
