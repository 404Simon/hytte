import { create } from "zustand";

import type { Schemas } from "../api/client";

export type Calendar = Schemas["Calendar"];
export type CalendarEvent = Schemas["SyncedEvent"];
export type Inbox = Schemas["Inbox"];
export type Project = Schemas["Project"] & {
  calendars: Calendar[];
  events: CalendarEvent[];
};

export interface Copy {
  ownerId: string | null;
  projects: Project[];
  inbox: Inbox;
}

export const EMPTY: Copy = {
  ownerId: null,
  projects: [],
  inbox: { projectInvites: [], eventInvites: [], news: [] },
};

export const useCopy = create<Copy>(() => EMPTY);

export function applyChanges(
  project: Schemas["Project"],
  known: Project | undefined,
  changes: Schemas["ProjectChanges"],
): Project {
  const removed = new Set(changes.removed);
  return {
    ...project,
    revision: changes.revision,
    calendars: merge(known?.calendars, changes.calendars, removed),
    events: merge(known?.events, changes.events, removed),
  };
}

function merge<T extends { id: string }>(known: T[] = [], changed: T[], removed: Set<string>): T[] {
  const items = new Map([...known, ...changed].map((item) => [item.id, item]));
  return [...items.values()].filter(({ id }) => !removed.has(id));
}
