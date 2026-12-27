import { Link } from "@tanstack/react-router";
import type { CSSProperties, ReactNode } from "react";

import { isEditable, isSameSeries, type Occurrence } from "../calendar/occurrences";
import { useCalendar } from "../calendar/use-calendar";
import { startChanging } from "./use-editor";

interface Props {
  occurrence: Occurrence;
  onOpen?: (() => void) | undefined;
  className: string;
  style: CSSProperties;
  children: ReactNode;
}

export function EventLink({ occurrence, onOpen, ...props }: Props) {
  const { openEvent } = useCalendar();

  function open() {
    onOpen?.();
    if (isEditable(occurrence)) changeOnSecondClick(occurrence);
  }

  return (
    <Link
      to="/"
      search={(previous) => ({ ...previous, event: occurrence.id })}
      onClick={open}
      data-event
      data-related={isSameSeries(occurrence, openEvent) || undefined}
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
