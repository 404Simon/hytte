import { Link } from "@tanstack/react-router";
import type { CSSProperties, ReactNode } from "react";

import type { Occurrence } from "../calendar/occurrences";
import { startChanging } from "./use-editor";

interface Props {
  occurrence: Occurrence;
  onOpen?: (() => void) | undefined;
  className: string;
  style: CSSProperties;
  children: ReactNode;
}

export function EventLink({ occurrence, onOpen, ...props }: Props) {
  function open() {
    onOpen?.();
    if (occurrence.project.role !== "viewer") changeOnSecondClick(occurrence);
  }

  return (
    <Link
      to="/"
      search={(previous) => ({ ...previous, event: occurrence.id })}
      onClick={open}
      {...props}
    />
  );
}

function changeOnSecondClick(occurrence: Occurrence) {
  document.addEventListener(
    "click",
    (event) => {
      if (event.detail !== 2) return;
      event.preventDefault();
      event.stopPropagation();
      startChanging(occurrence);
    },
    { capture: true, once: true },
  );
}
