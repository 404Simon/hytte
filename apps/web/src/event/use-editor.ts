import { create } from "zustand";

import type { Occurrence } from "../calendar/occurrences";
import type { Day } from "../time/days";
import type { Moment } from "../time/moments";

type Task =
  | { kind: "create"; day: Day; start: Moment | undefined }
  | { kind: "change"; occurrence: Occurrence };

export const useEditor = create<{ task: Task | null }>(() => ({ task: null }));

export function startCreating(day: Day, start?: Moment) {
  useEditor.setState({ task: { kind: "create", day, start } });
}

export function startChanging(occurrence: Occurrence) {
  useEditor.setState({ task: { kind: "change", occurrence } });
}

export function stopEditing() {
  useEditor.setState({ task: null });
}
