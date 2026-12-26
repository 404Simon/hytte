import { type ComponentProps, type ReactNode, useId } from "react";

const INPUT = "w-full rounded-2xl bg-hover px-4 text-base outline-offset-0";

interface Described {
  label: string;
  hint?: string;
}

export function Field({ label, hint, ...props }: Described & ComponentProps<"input">) {
  return (
    <Labelled label={label} hint={hint}>
      {(ids) => <input {...ids} className={`h-12 ${INPUT}`} {...props} />}
    </Labelled>
  );
}

export function TextArea({ label, hint, ...props }: Described & ComponentProps<"textarea">) {
  return (
    <Labelled label={label} hint={hint}>
      {(ids) => (
        <textarea {...ids} className={`field-sizing-content min-h-20 py-3 ${INPUT}`} {...props} />
      )}
    </Labelled>
  );
}

interface LabelledProps {
  label: string;
  hint: string | undefined;
  children: (ids: { id: string; "aria-describedby": string | undefined }) => ReactNode;
}

function Labelled({ label, hint, children }: LabelledProps) {
  const id = useId();
  const hintId = useId();
  return (
    <div className="grid gap-1.5">
      <label htmlFor={id} className="text-sm font-semibold text-soft">
        {label}
      </label>
      {children({ id, "aria-describedby": hint === undefined ? undefined : hintId })}
      {hint !== undefined && (
        <p id={hintId} className="text-sm text-soft">
          {hint}
        </p>
      )}
    </div>
  );
}
