import type { EventId } from "./schema";

const UUID = /^[\da-f]{8}(-[\da-f]{4}){3}-[\da-f]{12}$/;

function isEventId(value: string): value is EventId {
  return UUID.test(value);
}

export function newEventId(): EventId {
  const id = crypto.randomUUID();
  if (!isEventId(id)) throw new Error(`${id} is not an event id`);
  return id;
}
