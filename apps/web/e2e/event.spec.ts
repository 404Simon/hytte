import type { Locator, Page } from "@playwright/test";

import { asDay } from "../src/time/days";
import { openBand } from "./band";
import { logIn } from "./people";
import { expect, test } from "./test";

function rehearsalOn(page: Page, day: string) {
  return page.getByRole("region", { name: day }).getByRole("link", { name: "Rehearsal" });
}

async function openAgenda(page: Page) {
  const band = await openBand(page);
  const sheet = page.getByRole("dialog", { name: "Rehearsal" });
  await page.getByRole("link", { name: "Agenda" }).click();

  async function remove(event: Locator, scope: string) {
    await event.click();
    await sheet.getByRole("button", { name: "Delete" }).click();
    await page.getByRole("button", { name: scope }).click();
    await expect(sheet).toBeHidden();
  }

  return {
    ...band,
    first: rehearsalOn(page, "Tuesday 29 December"),
    second: rehearsalOn(page, "Tuesday 5 January"),
    third: rehearsalOn(page, "Tuesday 12 January"),
    sheet,
    remove,
  };
}

test("an event shows its details until it is closed", async ({ page }) => {
  const { second, sheet } = await openAgenda(page);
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
  const { first, second, third, remove } = await openAgenda(page);
  await remove(second, "Only this one");
  await expect(second).toBeHidden();
  await expect(first).toBeVisible();
  await expect(third).toBeVisible();

  await page.getByRole("button", { name: "Undo" }).click();
  await expect(second).toBeVisible();
});

test("all later occurrences are deleted and brought back", async ({ page }) => {
  const { first, second, third, remove } = await openAgenda(page);
  await remove(second, "This and all later ones");
  await expect(second).toBeHidden();
  await expect(third).toBeHidden();
  await expect(first).toBeVisible();

  await page.getByRole("button", { name: "Undo" }).click();
  await expect(second).toBeVisible();
  await expect(third).toBeVisible();
});

test("a single event is deleted after a confirmation", async ({ page }) => {
  await openAgenda(page);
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
  const { second, remove } = await openAgenda(page);
  await remove(second, "Only this one");
  await page.context().setOffline(true);
  await page.getByRole("button", { name: "Undo" }).click();
  await expect(page.getByText("can't reach the server")).toBeVisible();
});

test("answers are visible to the others", async ({ page }) => {
  const { first, sheet, addMember } = await openAgenda(page);
  await addMember("Oskar", "editor");
  await first.click();
  const guest = (name: string) => sheet.getByRole("listitem").filter({ hasText: name });
  await expect(guest("Oskar")).toContainText("No answer yet");
  await sheet.getByRole("button", { name: "I’m in" }).click();
  await expect(guest("Nina")).toContainText("Coming");
});

test("an answer given elsewhere appears", async ({ page }) => {
  const { first, sheet, addMember, rehearsal } = await openAgenda(page);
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
  await page.context().clearCookies();
  await page.goto("/login");
  await logIn(page, oskar);
  await page.getByRole("link", { name: "Agenda" }).click();
  await rehearsalOn(page, "Tuesday 29 December").click();
  const sheet = page.getByRole("dialog", { name: "Rehearsal" });
  await expect(sheet.getByRole("button", { name: "I’m in" })).toBeVisible();
  await expect(sheet.getByRole("button", { name: "Delete" })).toBeHidden();
});
