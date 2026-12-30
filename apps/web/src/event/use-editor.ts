import { create } from "zustand";

import type { Occurrence } from "../calendar/occurrences";
import type { Day } from "../time/days";
import type { Moment } from "../time/moments";
import type { Import } from "../wasm/hytte_wasm";

type Task =
  | { kind: "create"; day: Day; start: Moment | undefined }
  | { kind: "change"; occurrence: Occurrence }
  | { kind: "import"; imported: Import; index: number };

export const useEditor = create<{ task: Task | null }>(() => ({ task: null }));

export function startCreating(day: Day, start?: Moment) {
  useEditor.setState({ task: { kind: "create", day, start } });
}

export function startChanging(occurrence: Occurrence) {
  useEditor.setState({ task: { kind: "change", occurrence } });
}

export function startImporting(imported: Import, index = 0) {
  useEditor.setState({ task: { kind: "import", imported, index } });
}

export function stopEditing() {
  useEditor.setState({ task: null });
}
