import { api, type Schemas } from "../api/client";
import { newEventId } from "../api/event-id";
import type { EventId } from "../api/schema";
import { type Occurrence, occurrenceId } from "../calendar/occurrences";
import { change } from "../copy/sync";
import { dayOf } from "../time/moments";
import { laterPart, moveSeries } from "../wasm/hytte_wasm";
import { differs, type Draft, spanOf } from "./draft";
import { type Scope, scopesOf } from "./scope";

export async function createEvent(draft: Draft): Promise<EventId> {
  const { title, calendarId, location, description, audience, repeat } = draft;
  const id = newEventId();
  const schedule = { span: spanOf(draft), repeat };
  await change(
    api.POST("/events", {
      body: { id, calendarId, title, location, description, audience, schedule },
    }),
  );
  return id;
}

export function scopesFor(occurrence: Occurrence, before: Draft, after: Draft): readonly Scope[] {
  const wholeSeries =
    differs(before.repeat, after.repeat) || before.calendarId !== after.calendarId;
  return scopesOf(occurrence).filter((scope) => scope !== "this" || !wholeSeries);
}

export async function changeEvent(
  occurrence: Occurrence,
  before: Draft,
  after: Draft,
  scope: Scope,
): Promise<string> {
  const { event, date } = occurrence;
  const { id } = event;
  const span = differs(spanOf(before), spanOf(after)) ? spanOf(after) : undefined;
  const newDate = span ? dayOf(after.start) : date;
  switch (scope) {
    case "this": {
      const params = { path: { id, date } };
      const body = { ...changedDetails(before, after), ...(span && { span }) };
      await change(api.PATCH("/events/{id}/occurrences/{date}", { params, body }));
      return occurrence.id;
    }
    case "following": {
      const newId = newEventId();
      const params = { path: { id, date } };
      const changes = changedSeries(laterPart(event.schedule, date));
      const body = { newId, changes };
      await change(api.PATCH("/events/{id}/following/{date}", { params, body }));
      return occurrenceId(newId, newDate);
    }
    case "all": {
      const body = changedSeries(event.schedule);
      await change(api.PATCH("/events/{id}", { params: { path: { id } }, body }));
      return occurrenceId(id, newDate);
    }
  }

  function changedSeries(schedule: Schemas["Schedule"]): Schemas["ChangeEvent"] {
    const repeats = differs(before.repeat, after.repeat);
    const repeated = repeats ? { ...schedule, repeat: after.repeat } : schedule;
    return {
      ...changedDetails(before, after),
      ...(before.calendarId !== after.calendarId && { calendarId: after.calendarId }),
      ...((repeats || span) && { schedule: span ? moveSeries(repeated, date, span) : repeated }),
    };
  }
}

function changedDetails(before: Draft, after: Draft) {
  const { title, location, description, audience } = after;
  return {
    ...(title !== before.title && { title }),
    ...(location !== before.location && { location }),
    ...(description !== before.description && { description }),
    ...(differs(audience, before.audience) && { audience }),
  };
}
