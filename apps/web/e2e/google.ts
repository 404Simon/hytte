const CALENDAR = "http://localhost:4813/calendar/calendars";

export function googleOf(email: string) {
  async function call(path: string, body?: object) {
    const response = await fetch(`${CALENDAR}/${email}/events${path}`, {
      headers: { authorization: `Bearer access:${email}`, "content-type": "application/json" },
      ...(body && { method: "POST", body: JSON.stringify(body) }),
    });
    if (!response.ok) throw new Error(`${path}: ${response.status}`);
    return response.text();
  }
  return {
    add: (event: object) => call("", event),
    events: () => call(""),
  };
}

export function at(time: string) {
  return { dateTime: `2026-12-29T${time}:00`, timeZone: "Europe/Berlin" };
}
