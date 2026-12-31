import { clsx } from "clsx";
import { PanelLeft, PanelRight } from "lucide-react";
import type { ReactNode } from "react";

import { type Panel, togglePanel, usePanel } from "./panels";

const ICONS = { sidebar: PanelLeft, agenda: PanelRight };
const PANEL_KEYS: Record<Panel, string> = { sidebar: "s", agenda: "d" };

interface Props {
  panel: Panel;
  label: string;
  className: string;
  children?: ReactNode;
}

export function PanelButton({ panel, label, className, children }: Props) {
  const Icon = ICONS[panel];
  const shortcut = PANEL_KEYS[panel].toUpperCase();
  return (
    <button
      type="button"
      title={`${label} (${shortcut})`}
      aria-expanded={usePanel(panel)}
      aria-keyshortcuts={shortcut}
      onClick={() => togglePanel(panel)}
      className={clsx(
        "grid size-10 place-items-center rounded-full transition ease-out active:scale-95",
        className,
      )}
    >
      <Icon size={20} />
      <span className="sr-only">{label}</span>
      {children}
    </button>
  );
}
