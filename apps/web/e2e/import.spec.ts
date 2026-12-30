import type { Page } from "@playwright/test";

import { eventOn, openAgenda } from "./band";
import { expect, test } from "./test";

const DENTIST = ["UID:dentist", "SUMMARY:Dentist fri 15:00", "DTSTART:20270112T083000Z"];
const TRIP = [
  "UID:trip",
  "SUMMARY:Trip",
  "DTSTART;VALUE=DATE:20261229",
  "DTEND;VALUE=DATE:20261231",
];
const COURSE = [
  "UID:course",
  "SUMMARY:Course",
  "DTSTART:20270113T170000Z",
  "RRULE:FREQ=WEEKLY;COUNT=5",
  "EXDATE:20270120T170000Z",
];

function calendarFile(...events: string[][]) {
  const lines = events.flatMap((event) => ["BEGIN:VEVENT", ...event, "END:VEVENT"]);
  const content = ["BEGIN:VCALENDAR", "VERSION:2.0", ...lines, "END:VCALENDAR", ""].join("\r\n");
  return { name: "events.ics", mimeType: "text/calendar", buffer: Buffer.from(content) };
}

async function choose(page: Page, file: ReturnType<typeof calendarFile>) {
  await page.getByRole("button", { name: "New event" }).click();
  await page.getByLabel("Import calendar files").setInputFiles(file);
}

async function drop(page: Page, file: ReturnType<typeof calendarFile>) {
  const transfer = await page.evaluateHandle(
    ({ name, content }) => {
      const data = new DataTransfer();
      data.items.add(new File([content], name));
      return data;
    },
    { name: file.name, content: file.buffer.toString() },
  );
  await page.dispatchEvent("body", "drop", { dataTransfer: transfer });
}

test("the events of a file are added one by one", async ({ page }) => {
  await openAgenda(page);
  await choose(page, calendarFile(DENTIST, TRIP, COURSE));
  const editor = page.getByRole("dialog", { name: "New event" });
  await expect(editor).toContainText("Event 1 of 3");
  await expect(editor).toContainText("Hytte could not import everything.");
  await expect(editor.getByLabel("Title")).toHaveValue("Trip");
  await expect(editor.getByLabel("Ends")).toHaveValue("2026-12-30");
  await editor.getByRole("button", { name: "Skip" }).click();

  await expect(editor).toContainText("Event 2 of 3");
  await expect(editor.getByLabel("Title")).toHaveValue("Dentist fri 15:00");
  await expect(editor.getByLabel("Starts")).toHaveValue("2027-01-12T09:30");
  await editor.getByLabel("Title").fill("Dentist");
  await editor.getByRole("button", { name: "Add event" }).click();

  await expect(editor).toContainText("Event 3 of 3");
  await expect(editor.getByLabel("How many times")).toHaveValue("5");
  await editor.getByRole("button", { name: "Cancel" }).click();
  await expect(editor).toBeHidden();
  await expect(eventOn(page, "Tuesday 12 January", "Dentist")).toBeVisible();
  await expect(page.getByRole("main").getByRole("link", { name: /Trip|Course/ })).toHaveCount(0);
});

test("a dropped file opens its event but never replaces an open form", async ({ page }) => {
  await openAgenda(page);
  const editor = page.getByRole("dialog", { name: "New event" });
  await page.getByRole("button", { name: "New event" }).click();
  await editor.getByLabel("Title").fill("Coffee");
  await drop(page, calendarFile(DENTIST));
  await expect(editor.getByLabel("Title")).toHaveValue("Coffee");
  await editor.getByRole("button", { name: "Cancel" }).click();
  await expect(editor).toBeHidden();

  await drop(page, calendarFile(DENTIST));
  await expect(editor.getByLabel("Title")).toHaveValue("Dentist fri 15:00");
  await expect(editor).not.toContainText("Event 1 of 1");
});

test("a file without events is explained", async ({ page }) => {
  await openAgenda(page);
  await drop(page, calendarFile());
  await expect(page.getByText("There is no event in here that Hytte can read.")).toBeVisible();
});
