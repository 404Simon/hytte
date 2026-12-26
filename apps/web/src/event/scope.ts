import type { Occurrence } from "../calendar/occurrences";
import { dayOf } from "../time/moments";

const SCOPES = ["this", "following", "all"] as const;
export type Scope = (typeof SCOPES)[number];

export function scopesOf({ event, date }: Occurrence): readonly Scope[] {
  const { span } = event.schedule;
  const firstDay = span.kind === "allDay" ? span.start : dayOf(span.start.local);
  return date === firstDay ? SCOPES.filter((scope) => scope !== "following") : SCOPES;
}
