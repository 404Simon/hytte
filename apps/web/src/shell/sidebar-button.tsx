import { type ReactNode, useEffect, useRef } from "react";

import { useTexts } from "../texts";
import { IncompleteMark } from "./incomplete-mark";
import { useSidebar } from "./use-sidebar";

export function SidebarButton({ className, children }: { className: string; children: ReactNode }) {
  const { sidebar } = useTexts();
  const { open, show } = useSidebar();
  const button = useRef<HTMLButtonElement>(null);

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
      <IncompleteMark />
    </button>
  );
}
