import type { Locator, Page } from "@playwright/test";

import { asDay } from "../src/time/days";
import { eventOn, openAgenda, openBand, overflowOf, timed } from "./band";
import { switchTo } from "./people";
import { expect, test } from "./test";

const FIRST = "Tuesday 29 December";

async function openRehearsals(page: Page) {
  const band = await openAgenda(page);
  const sheet = page.getByRole("dialog", { name: "Rehearsal" });

  async function remove(event: Locator, scope: string) {
    await event.click();
    await sheet.getByRole("button", { name: "Delete" }).click();
    await page.getByRole("button", { name: scope }).click();
    await expect(sheet).toBeHidden();
  }

  return {
    ...band,
    first: eventOn(page, FIRST, "Rehearsal"),
    second: eventOn(page, "Tuesday 5 January", "Rehearsal"),
    third: eventOn(page, "Tuesday 12 January", "Rehearsal"),
    sheet,
    remove,
  };
}

test("an event shows its details until it is closed", async ({ page }) => {
  const { second, sheet } = await openRehearsals(page);
  await second.click();
  await expect(sheet).toContainText("Tuesday 5 January");
  await expect(sheet).toContainText("19:00 – 21:30");
  await expect(sheet).toContainText("Studio 4");
  await expect(sheet).toContainText("Every week");
  await page.reload();
  await expect(sheet).toContainText("Tuesday 5 January");
  await page.keyboard.press("Escape");
  await expect(sheet).toBeHidden();
  await second.click();
  await expect(sheet).toBeVisible();
  await page.goBack();
  await expect(sheet).toBeHidden();
});

test("one occurrence is deleted and brought back", async ({ page }) => {
  const { first, second, third, remove } = await openRehearsals(page);
  await remove(second, "Only this one");
  await expect(second).toBeHidden();
  await expect(first).toBeVisible();
  await expect(third).toBeVisible();

  await page.getByRole("button", { name: "Undo" }).click();
  await expect(second).toBeVisible();
});

test("all later occurrences are deleted and brought back", async ({ page }) => {
  const { first, second, third, remove } = await openRehearsals(page);
  await remove(second, "This and all later ones");
  await expect(second).toBeHidden();
  await expect(third).toBeHidden();
  await expect(first).toBeVisible();

  await page.getByRole("button", { name: "Undo" }).click();
  await expect(second).toBeVisible();
  await expect(third).toBeVisible();
});

test("a single event is deleted after a confirmation", async ({ page }) => {
  await openRehearsals(page);
  const recording = page.getByRole("main").getByRole("link", { name: "Recording" });
  await recording.first().click();
  const sheet = page.getByRole("dialog", { name: "Recording" });
  await sheet.getByRole("button", { name: "Delete" }).click();
  const confirmation = page.getByRole("dialog", { name: "Delete" });
  await confirmation.getByRole("button", { name: "Cancel" }).click();
  await expect(confirmation).toBeHidden();
  await sheet.getByRole("button", { name: "Delete" }).click();
  await confirmation.getByRole("button", { name: "Delete" }).click();
  await expect(recording).toHaveCount(0);
});

test("a failed undo says so", async ({ page }) => {
  const { second, remove } = await openRehearsals(page);
  await remove(second, "Only this one");
  const undo = page.getByRole("button", { name: "Undo" });
  await expect(undo).toBeVisible();
  await page.context().setOffline(true);
  await undo.click();
  await expect(page.getByText("can't reach the server")).toBeVisible();
});

test("answers are visible to the others", async ({ page }) => {
  const { first, sheet, addMember } = await openRehearsals(page);
  await addMember("Oskar", "editor");
  await first.click();
  const guest = (name: string) => sheet.getByRole("listitem").filter({ hasText: name });
  await expect(guest("Oskar")).toContainText("No answer yet");
  await sheet.getByRole("button", { name: "I’m in" }).click();
  await expect(guest("Nina")).toContainText("Coming");
});

test("an answer given elsewhere appears", async ({ page }) => {
  const { first, sheet, addMember, rehearsal } = await openRehearsals(page);
  const oskar = await addMember("Oskar", "viewer");
  await first.click();
  const guest = sheet.getByRole("listitem").filter({ hasText: "Oskar" });
  await expect(guest).toContainText("No answer yet");
  await oskar.api.PUT("/events/{id}/occurrences/{date}/answer", {
    params: { path: { id: rehearsal, date: asDay("2026-12-29") } },
    body: { answer: "no" },
  });
  await expect(guest).toContainText("Not coming");
});

test("viewers can answer but not delete", async ({ page }) => {
  const { addMember } = await openBand(page);
  const oskar = await addMember("Oskar", "viewer");
  await switchTo(page, oskar);
  await page.getByRole("link", { name: "Agenda" }).click();
  await eventOn(page, FIRST, "Rehearsal").click();
  const sheet = page.getByRole("dialog", { name: "Rehearsal" });
  await expect(sheet.getByRole("button", { name: "I’m in" })).toBeVisible();
  await expect(sheet.getByRole("button", { name: "Delete" })).toBeHidden();
});

test("long words and links fit into the details and the form of an event", async ({ page }) => {
  const { api, project, createEvent } = await openBand(page);
  const word = "Donaudampfschifffahrtsgesellschaftskapitänsversammlung";
  await api.POST("/projects/{id}/calendars", {
    params: { path: { id: project.id } },
    body: { name: word, color: "#33b679" },
  });
  const link = `https://example.org/${"meeting".repeat(20)}`;
  await createEvent({
    title: word,
    location: link,
    description: `${word}${word} ${link}`,
    schedule: { span: timed("2026-12-26", "15:00", "16:30") },
  });
  await page.goto("/?view=agenda");
  await eventOn(page, "Saturday 26 December", word).click();
  const details = page.getByRole("dialog", { name: word });
  await expect(details.getByRole("link", { name: link })).toHaveCount(2);
  expect(await overflowOf(details)).toBe(0);
  await details.getByRole("button", { name: "Edit" }).click();
  const form = page.getByRole("dialog", { name: "Edit event" });
  await expect(form.getByRole("radio", { name: word })).toBeVisible();
  expect(await overflowOf(form)).toBe(0);
});
