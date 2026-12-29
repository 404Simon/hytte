import { Eye, EyeOff } from "lucide-react";
import { type ComponentProps, type ReactNode, useId, useState } from "react";

import { useTexts } from "../texts";

const INPUT = "w-full rounded-2xl bg-hover px-4 text-base outline-offset-0";

interface Described {
  label: string;
  hint?: string;
}

export function Field({ label, hint, ...props }: Described & ComponentProps<"input">) {
  return (
    <Labelled label={label} hint={hint}>
      {(ids) =>
        props.type === "password" ? (
          <SecretInput {...ids} {...props} />
        ) : (
          <input {...ids} className={`h-12 ${INPUT}`} {...props} />
        )
      }
    </Labelled>
  );
}

function SecretInput(props: ComponentProps<"input">) {
  const { common } = useTexts();
  const [revealed, setRevealed] = useState(false);
  const Icon = revealed ? EyeOff : Eye;
  return (
    <div className="relative">
      <input
        {...props}
        type={revealed ? "text" : "password"}
        className={`h-12 pr-12 [&::-ms-reveal]:hidden ${INPUT}`}
      />
      <button
        type="button"
        aria-label={common.reveal}
        aria-pressed={revealed}
        onClick={() => setRevealed(!revealed)}
        className="absolute inset-y-0 right-0 grid size-12 place-items-center rounded-2xl text-soft hover:text-ink"
      >
        <Icon size={20} />
      </button>
    </div>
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
