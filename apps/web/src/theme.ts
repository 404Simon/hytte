import { create } from "zustand";
import { persist } from "zustand/middleware";

export type Theme = "system" | "light" | "dark";

export const useTheme = create<{ theme: Theme }>()(
  persist((): { theme: Theme } => ({ theme: "system" }), { name: "theme" }),
);

function apply({ theme }: { theme: Theme }) {
  document.documentElement.style.colorScheme = theme === "system" ? "" : theme;
}

apply(useTheme.getState());
useTheme.subscribe(apply);
