import { type ReactNode, useEffect, useRef } from "react";

import { useHiddenCalendars } from "../calendar/hidden-calendars";
import { listedProjects, useCopy } from "../copy/copy";
import { useTexts } from "../texts";
import { useSidebar } from "./use-sidebar";

export function SidebarButton({ className, children }: { className: string; children: ReactNode }) {
  const { sidebar } = useTexts();
  const { open, show } = useSidebar();
  const copy = useCopy();
  const { hidden } = useHiddenCalendars();
  const button = useRef<HTMLButtonElement>(null);
  const incomplete = listedProjects(copy).some(({ calendars }) =>
    calendars.some(({ id }) => hidden.includes(id)),
  );

  useEffect(() => {
    if (!open) return;
    const opener = button.current;
    return () => opener?.focus();
  }, [open]);

  return (
    <button
      ref={button}
      type="button"
      aria-expanded={open}
      onClick={() => void show()}
      className={`relative ${className}`}
    >
      {children}
      <span className="sr-only">{sidebar.title}</span>
      {incomplete && (
        <span className="absolute top-0 right-0 size-3 rounded-full border-2 border-panel bg-accent fold:-top-1.5 fold:-right-1.5 fold:border-side">
          <span className="sr-only">({sidebar.incomplete})</span>
        </span>
      )}
    </button>
  );
}
