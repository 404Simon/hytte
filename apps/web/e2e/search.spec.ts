import type { Page } from "@playwright/test";

import { newEventId } from "../src/api/event-id";
import { asDay } from "../src/time/days";
import { openBand, timed } from "./band";
import { expect, test } from "./test";

async function openSearch(page: Page) {
  await page.getByRole("button", { name: "Search" }).click();
  const dialog = page.getByRole("dialog", { name: "Search" });
  const results = (section: string) =>
    dialog.getByRole("region", { name: section }).getByRole("link");
  return {
    dialog,
    field: dialog.getByRole("searchbox"),
    upcoming: results("Upcoming"),
    past: results("Past"),
  };
}

test("search opens an event on its day", async ({ page }) => {
  const { createEvent } = await openBand(page);
  await createEvent({
    title: "Café with Zoë",
    schedule: { span: timed("2038-03-09", "15:00", "16:30") },
  });
  const { dialog, field, upcoming } = await openSearch(page);
  await expect(dialog).toContainText("Finds titles, places");
  await field.fill("zoe caf");
  await expect(upcoming).toHaveText(["Café with ZoëRehearsals9 Mar 203815:00"]);
  await upcoming.click();
  await expect(dialog).toBeHidden();
  await expect(page.getByRole("dialog", { name: "Café with Zoë" })).toContainText(
    "Tuesday 9 March",
  );
  await expect(page).toHaveURL(/day=2038-03-09/);
});

test("upcoming events come before past ones", async ({ page }) => {
  const { createEvent } = await openBand(page);
  const days = ["2037-12-20", "2038-01-20", "2037-11-20", "2037-12-30"];
  for (const day of days) {
    await createEvent({
      title: `Concert ${day}`,
      schedule: { span: timed(day, "20:00", "22:00") },
    });
  }
  const { dialog, field, upcoming, past } = await openSearch(page);
  await field.fill("concert");
  await expect(upcoming).toContainText(["Concert 2037-12-30", "Concert 2038-01-20"]);
  await expect(past).toContainText(["Concert 2037-12-20", "Concert 2037-11-20"]);
  await field.fill("concert berlin");
  await expect(dialog).toContainText("No events found");
});

test("a series appears once, a date with its own title appears for it", async ({ page }) => {
  const { api, createEvent } = await openBand(page);
  const id = newEventId();
  await createEvent({
    id,
    title: "Choir",
    schedule: {
      span: timed("2037-12-01", "19:00", "21:30"),
      repeat: { rule: "FREQ=WEEKLY", end: { kind: "never" } },
    },
  });
  await api.PATCH("/events/{id}/occurrences/{date}", {
    params: { path: { id, date: asDay("2037-12-29") } },
    body: { title: "Dress run" },
  });
  const { field, upcoming, past } = await openSearch(page);
  await field.fill("choir");
  await expect(upcoming).toHaveCount(1);
  await expect(upcoming).toContainText("5 Jan 2038");
  await expect(past).toHaveCount(0);
  await field.fill("dress");
  await expect(upcoming).toHaveCount(1);
  await expect(upcoming).toContainText("Tue 29 Dec");
});

test("search finds events by calendar and project", async ({ page }) => {
  await openBand(page);
  const { field, upcoming } = await openSearch(page);
  await field.fill("recording band");
  await expect(upcoming).toHaveCount(1);
  await field.fill("recording rehearsals");
  await expect(upcoming).toHaveCount(1);
});

test("a long list of results grows on request", async ({ page }) => {
  const { createToday } = await openBand(page);
  await Promise.all(Array.from({ length: 35 }, (_, number) => createToday(`Take ${number}`)));
  const { dialog, field, upcoming } = await openSearch(page);
  await field.fill("take");
  await expect(upcoming).toHaveCount(30);
  await dialog.getByRole("button", { name: "Show more" }).click();
  await expect(upcoming).toHaveCount(35);
});
