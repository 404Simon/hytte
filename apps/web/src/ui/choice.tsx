import { useId } from "react";

import { keysOf } from "../keys";

interface Props<T extends string> {
  label: string;
  options: Record<T, string>;
  value: T;
  onChange: (value: T) => void;
}

export function Choice<T extends string>({ label, options, value, onChange }: Props<T>) {
  const name = useId();
  return (
    <fieldset>
      <legend className="mb-1.5 text-sm font-semibold text-soft">{label}</legend>
      <div className="flex rounded-full bg-hover p-1">
        {keysOf(options).map((option) => (
          <label
            key={option}
            className="relative flex h-10 flex-1 cursor-pointer items-center justify-center rounded-full px-4 font-bold text-soft transition ease-out has-checked:bg-panel has-checked:text-ink has-focus-visible:outline-2 has-focus-visible:outline-accent"
          >
            <input
              type="radio"
              name={name}
              checked={option === value}
              onChange={() => onChange(option)}
              className="sr-only"
            />
            {options[option]}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
