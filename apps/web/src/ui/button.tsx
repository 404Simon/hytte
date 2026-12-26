import { clsx } from "clsx";
import type { ComponentProps } from "react";

const LOOKS = {
  primary: "bg-accent text-on-accent hover:brightness-105",
  quiet: "bg-hover text-ink hover:brightness-105",
};

interface Props extends ComponentProps<"button"> {
  look?: keyof typeof LOOKS;
}

export function Button({ look = "primary", className, ...props }: Props) {
  return (
    <button
      type="button"
      className={clsx(
        "h-11 rounded-full px-5 font-bold transition ease-out active:scale-97 disabled:pointer-events-none disabled:opacity-60",
        LOOKS[look],
        className,
      )}
      {...props}
    />
  );
}
