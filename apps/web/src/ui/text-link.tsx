import { createLink } from "@tanstack/react-router";
import type { ComponentProps } from "react";

export const TextLink = createLink((props: ComponentProps<"a">) => (
  <a
    {...props}
    className="justify-self-center rounded-lg p-2 font-semibold text-accent-text hover:underline"
  >
    {props.children}
  </a>
));
