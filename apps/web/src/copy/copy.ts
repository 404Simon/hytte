import { create } from "zustand";

import type { Schemas } from "../api/client";

export type Calendar = Schemas["Calendar"];
export type CalendarEvent = Schemas["SyncedEvent"];
export type Inbox = Schemas["Inbox"];
export type Sidebar = Schemas["Sidebar"];
export type Project = Schemas["Project"] & {
  calendars: Calendar[];
  events: CalendarEvent[];
};

export interface Copy {
  ownerId: string | null;
  projects: Project[];
  inbox: Inbox;
  sidebar: Sidebar;
}

export const EMPTY: Copy = {
  ownerId: null,
  projects: [],
  inbox: { projectInvites: [], eventInvites: [], news: [] },
  sidebar: { projectOrder: [], calendarOrder: [], hiddenProjects: [], hiddenCalendars: [] },
};

export const useCopy = create<Copy>(() => EMPTY);

export function listedProjects({
  projects,
  sidebar: { hiddenProjects, hiddenCalendars },
}: Pick<Copy, "projects" | "sidebar">): Project[] {
  return projects
    .filter(({ id }) => !hiddenProjects.includes(id))
    .map((project) => ({
      ...project,
      calendars: project.calendars.filter(({ id }) => !hiddenCalendars.includes(id)),
    }));
}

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
