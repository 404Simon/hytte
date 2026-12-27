import { create } from "zustand";
import { persist } from "zustand/middleware";

import type { Project } from "../copy/copy";

interface FoldedProjects {
  folded: Project["id"][];
}

export const useFoldedProjects = create<FoldedProjects>()(
  persist((): FoldedProjects => ({ folded: [] }), { name: "folded-projects" }),
);

export function toggleFolded({ id }: Project) {
  useFoldedProjects.setState(({ folded }) => ({
    folded: folded.includes(id) ? folded.filter((other) => other !== id) : [...folded, id],
  }));
}
