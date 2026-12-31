import { createServer } from "node:http";

const LECTURE = [
  "BEGIN:VCALENDAR",
  "BEGIN:VEVENT",
  "UID:lecture",
  "DTSTART;TZID=Europe/Berlin:20371201T100000",
  "DTEND;TZID=Europe/Berlin:20371201T120000",
  "RRULE:FREQ=WEEKLY",
  "SUMMARY:Statistics",
  "LOCATION:Room 204",
  "END:VEVENT",
  "END:VCALENDAR",
  "",
].join("\r\n");

const BROKEN = "BEGIN:VEVENT\r\nUID:broken\r\nEND:VEVENT\r\nBEGIN:VEVENT";

const ANSWERS = new Map<string | undefined, string>([
  ["/timetable.ics", LECTURE],
  ["/partial.ics", LECTURE.replace("BEGIN:VEVENT", BROKEN)],
  ["/large.ics", "x".repeat(6 * 1024 * 1024)],
]);

export async function openFeed() {
  const server = createServer(({ url }, response) => {
    response.end(ANSWERS.get(url) ?? "<title>Log in</title>");
  });
  await new Promise<void>((resolve) => {
    server.listen(0, "127.0.0.1", resolve);
  });
  const address = server.address();
  if (address === null || typeof address === "string") throw new Error("The feed has no port");
  return {
    address: `http://127.0.0.1:${address.port}`,
    [Symbol.dispose]: () => {
      server.close();
    },
  };
}
