import type { Locator, Page } from "@playwright/test";

import { openBand, timed } from "./band";
import { expect, test } from "./test";

test.use({ viewport: { width: 1440, height: 1000 } });

function colorOf(event: Locator) {
  return event.evaluate((element) => getComputedStyle(element).color);
}

async function openRecording(page: Page) {
  const sheet = page.getByRole("dialog", { name: "Recording" });
  await page.getByRole("main").getByRole("link", { name: "Recording" }).first().click();
  await expect(sheet).toBeVisible();
  return sheet;
}

for (const view of ["month", "week", "agenda"]) {
  test(`other events fade in the ${view} while one is open`, async ({ page }) => {
    await openBand(page);
    await page.goto(`/?view=${view}&day=2037-12-28`);
    const main = page.getByRole("main");
    const recording = main.getByRole("link", { name: "Recording" }).first();
    const rehearsal = main.getByRole("link", { name: "Rehearsal" }).last();
    const recordingColor = await colorOf(recording);
    const rehearsalColor = await colorOf(rehearsal);
    await openRecording(page);
    await expect(rehearsal).not.toHaveCSS("color", rehearsalColor);
    await expect(recording).toHaveCSS("color", recordingColor);
    await page.keyboard.press("Escape");
    await expect(rehearsal).toHaveCSS("color", rehearsalColor);
  });
}

test("nothing fades when the open event is in another week", async ({ page }) => {
  await openBand(page);
  await page.goto("/?view=week&day=2037-12-28");
  const main = page.getByRole("main");
  const sheet = await openRecording(page);
  await page.getByRole("button", { name: "Forward" }).click();
  await expect(sheet).toBeVisible();
  const rehearsal = main.getByRole("link", { name: "Rehearsal" });
  await expect(main.getByRole("link", { name: "Recording" })).toHaveCount(0);
  const color = await colorOf(rehearsal);
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
  await expect(rehearsal).toHaveCSS("color", color);
});

test("an open event comes out from behind the other events of its day", async ({ page }) => {
  const { createEvent } = await openBand(page);
  const titles = ["Load in", "Soundcheck", "Doors", "Support", "Concert", "Encore", "Load out"];
  for (const [index, title] of titles.entries()) {
    const span = timed("2037-12-16", `${12 + index}:00`, `${12 + index}:30`);
    await createEvent({ title, schedule: { span } });
  }
  const main = page.getByRole("main");
  const more = main.getByRole("button", { name: "4 more" });
  const last = main.getByRole("link", { name: "Load out" });
  await expect(more).toBeVisible();
  await expect(last).toHaveCount(0);
  const shown = await main.getByRole("link").allInnerTexts();
  await more.click();
  await page.getByRole("dialog").getByRole("link", { name: "Load out" }).click();
  await expect(last).toBeVisible();
  await expect(main.getByRole("link")).toHaveCount(shown.length);
  await expect(more).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(last).toHaveCount(0);
  expect(await main.getByRole("link").allInnerTexts()).toEqual(shown);
});

test("the other dates of an open series stay visible", async ({ page }) => {
  const { createEvent } = await openBand(page);
  for (const [index, title] of ["Load in", "Soundcheck", "Doors", "Support"].entries()) {
    const span = timed("2037-12-22", `${12 + index}:00`, `${12 + index}:30`);
    await createEvent({ title, schedule: { span } });
  }
  const main = page.getByRole("main");
  const rehearsals = main.getByRole("link", { name: "Rehearsal" });
  const doors = main.getByRole("link", { name: "Doors" });
  await expect(main.getByRole("button", { name: "2 more" })).toBeVisible();
  await expect(rehearsals).toHaveCount(4);
  await expect(doors).toBeVisible();

  await rehearsals.first().click();
  await expect(rehearsals).toHaveCount(5);
  await expect(doors).toHaveCount(0);
  await expect(main.locator("[data-event][aria-current=page]")).toHaveCount(1);
  await expect(rehearsals.first()).toHaveAttribute("aria-current", "page");
  const related = await colorOf(rehearsals.nth(1));
  expect(related).not.toBe(await colorOf(main.getByRole("link", { name: "Load in" })));

  await page.keyboard.press("Escape");
  await expect(rehearsals).toHaveCount(4);
  await expect(doors).toBeVisible();
});

test("an event stays open and shows its other dates in other weeks and views", async ({ page }) => {
  const { createEvent } = await openBand(page);
  await createEvent({
    title: "Concert",
    schedule: { span: timed("2038-01-05", "10:00", "12:00") },
  });
  await page.goto("/?view=week&day=2037-12-28");
  const main = page.getByRole("main");
  const sheet = page.getByRole("dialog", { name: "Rehearsal" });
  const rehearsal = main.getByRole("link", { name: "Rehearsal" });
  const concert = main.getByRole("link", { name: "Concert" });
  await rehearsal.click();
  await page.getByRole("button", { name: "Forward" }).click();
  await expect(sheet).toContainText("Tuesday 29 December");
  await expect(rehearsal).toBeVisible();
  expect(await colorOf(rehearsal)).not.toBe(await colorOf(concert));
  await page.getByRole("link", { name: "Month" }).click();
  await expect(sheet).toContainText("Tuesday 29 December");
  await page.getByRole("button", { name: "Forward" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("February 2038");
  await expect(rehearsal).not.toHaveCount(0);
  await page.getByRole("button", { name: "Today" }).click();
  await expect(sheet).toBeVisible();
});
