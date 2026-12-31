import type { ComponentProps } from "react";

export function RowButton(props: Omit<ComponentProps<"button">, "type" | "className">) {
  return (
    <button
      type="button"
      className="grid h-8 w-0 shrink-0 place-items-center overflow-hidden text-faint group-hover/row:w-7 hover:text-ink focus-visible:w-7 disabled:invisible pointer-coarse:w-7 pointer-coarse:h-12 pointer-coarse:w-10"
      {...props}
    />
  );
}
