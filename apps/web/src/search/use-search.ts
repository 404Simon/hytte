import { useEffect } from "react";
import { create } from "zustand";

export const useSearchDialog = create<{ open: boolean }>(() => ({ open: false }));

export function openSearch() {
  useSearchDialog.setState({ open: true });
}

export function closeSearch() {
  useSearchDialog.setState({ open: false });
}

export function useSearchShortcut() {
  useEffect(() => {
    document.addEventListener("keydown", openOnShortcut);
    return () => document.removeEventListener("keydown", openOnShortcut);
  }, []);
}

function openOnShortcut(event: KeyboardEvent) {
  const isOn = (selector: string) =>
    event.target instanceof Element && event.target.closest(selector) !== null;
  const command = event.ctrlKey || event.metaKey;
  const pressed = command
    ? event.key === "k"
    : event.key === "/" && !isOn("input:not([type=checkbox], [type=radio]), select, textarea");
  if (!pressed || isOn("[role=dialog]:not([data-docked])")) return;
  event.preventDefault();
  openSearch();
}
