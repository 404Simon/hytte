import { create } from "zustand";
import { persist } from "zustand/middleware";

export type Theme = "system" | "light" | "dark";

export const useTheme = create<{ theme: Theme }>()(
  persist((): { theme: Theme } => ({ theme: "system" }), { name: "theme" }),
);

function apply({ theme }: { theme: Theme }) {
  document.documentElement.style.colorScheme = theme === "system" ? "" : theme;
  for (const meta of document.querySelectorAll<HTMLMetaElement>("meta[data-scheme]")) {
    const { scheme } = meta.dataset;
    if (theme === "system") meta.media = `(prefers-color-scheme: ${scheme})`;
    else meta.media = theme === scheme ? "all" : "not all";
  }
}

apply(useTheme.getState());
useTheme.subscribe(apply);
