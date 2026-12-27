import { ChevronDown } from "lucide-react";
import type { ComponentProps } from "react";

import { keysOf } from "../keys";

interface Props<T extends string> extends Omit<ComponentProps<"select">, "onChange" | "value"> {
  label: string;
  options: Partial<Record<T, string>>;
  value: T;
  onChoose: (value: T) => void;
}

export function Select<T extends string>({ label, options, onChoose, ...props }: Props<T>) {
  const values = keysOf(options);
  return (
    <span className="relative inline-flex items-center">
      <select
        aria-label={label}
        onChange={(event) => {
          const chosen = values.find((value) => value === event.target.value);
          if (chosen !== undefined) onChoose(chosen);
        }}
        className="h-11 w-full appearance-none rounded-full bg-hover pr-9 pl-4 font-semibold"
        {...props}
      >
        {values.map((value) => (
          <option key={value} value={value}>
            {options[value]}
          </option>
        ))}
      </select>
      <ChevronDown size={16} className="pointer-events-none absolute right-3.5" />
    </span>
  );
}
