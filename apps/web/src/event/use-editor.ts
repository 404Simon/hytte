import { create } from "zustand";

import type { Occurrence } from "../calendar/occurrences";
import type { Day } from "../time/days";

type Task = { kind: "create"; day: Day } | { kind: "change"; occurrence: Occurrence };

export const useEditor = create<{ task: Task | null }>(() => ({ task: null }));

export function startCreating(day: Day) {
  useEditor.setState({ task: { kind: "create", day } });
}

export function startChanging(occurrence: Occurrence) {
  useEditor.setState({ task: { kind: "change", occurrence } });
}

export function stopEditing() {
  useEditor.setState({ task: null });
}
