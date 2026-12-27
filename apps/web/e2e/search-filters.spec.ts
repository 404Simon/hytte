import type { Page } from "@playwright/test";

import { required } from "../src/api/client";
import { asDay } from "../src/time/days";
import { openBand } from "./band";
import { expect, test } from "./test";

async function openFilters(page: Page) {
  await page.getByRole("button", { name: "Search" }).click();
  const dialog = page.getByRole("dialog", { name: "Search" });
  await dialog.getByRole("button", { name: "Filters", exact: true }).click();
  return { dialog, results: dialog.getByRole("link") };
}

test("calendars narrow the results until the filters are cleared", async ({ page }) => {
  const { api, project, createToday, createEvent } = await openBand(page);
  const stage = await required(
    api.POST("/projects/{id}/calendars", {
      params: { path: { id: project.id } },
      body: { name: "Stage", color: "#33b679" },
    }),
  );
  await createToday("Soundcheck");
  await createEvent({
    title: "Concert",
    calendarId: stage.id,
    schedule: { span: { kind: "allDay", start: asDay("2027-01-09"), end: asDay("2027-01-10") } },
  });
  const { dialog, results } = await openFilters(page);
  await dialog.getByText("Stage").click();
  await expect(results).toContainText(["Concert"]);
  await expect(results).toHaveCount(1);
  await dialog.getByRole("button", { name: "Band" }).click();
  await expect(results).toHaveCount(4);
  await dialog.getByRole("searchbox").fill("sound");
  await expect(results).toContainText(["Soundcheck"]);
  await expect(dialog.getByRole("button", { name: "Filters (1)" })).toBeVisible();
  await dialog.getByRole("button", { name: "Clear filters" }).click();
  await expect(dialog.getByRole("button", { name: "Filters", exact: true })).toBeVisible();
  await dialog.getByRole("button", { name: "Close" }).click();
  await expect(dialog).toBeHidden();
});

test("a series shows its first date in the chosen days", async ({ page }) => {
  await openBand(page);
  const { dialog, results } = await openFilters(page);
  await dialog.getByLabel("From").fill("2026-12-07");
  await dialog.getByLabel("To", { exact: true }).fill("2026-12-20");
  await expect(results).toHaveCount(1);
  await expect(results).toContainText("Tue 8 Dec");
  await dialog.getByLabel("From").fill("2026-12-28");
  await dialog.getByLabel("To", { exact: true }).fill("2026-12-28");
  await expect(results).toHaveCount(1);
  await expect(results).toContainText("Recording");
});

test("filters start fresh every time", async ({ page }) => {
  await openBand(page);
  const { dialog, results } = await openFilters(page);
  await dialog.getByLabel("Repetition").selectOption("Repeating only");
  await expect(results).toHaveCount(1);
  await expect(results).toContainText("Rehearsal");
  await dialog.getByLabel("Repetition").selectOption("Single only");
  await expect(results).toContainText(["Recording"]);
  await dialog.getByRole("button", { name: "Close" }).click();
  await page.getByRole("button", { name: "Search" }).click();
  await expect(results).toHaveCount(0);
  await expect(dialog.getByRole("button", { name: "Filters", exact: true })).toBeVisible();
});

test("people and answers narrow the results", async ({ page }) => {
  const { api, rehearsal, nina, addMember, createEvent } = await openBand(page);
  const oskar = await addMember("Oskar", "editor");
  await createEvent({
    title: "Solo practice",
    audience: { kind: "chosen", members: [nina.id] },
    schedule: { span: { kind: "allDay", start: asDay("2026-12-27"), end: asDay("2026-12-28") } },
  });
  await api.PUT("/events/{id}/occurrences/{date}/answer", {
    params: { path: { id: rehearsal, date: asDay("2027-01-05") } },
    body: { answer: "no" },
  });
  const { dialog, results } = await openFilters(page);
  const person = dialog.getByLabel("Person");
  await person.selectOption(`Oskar (${oskar.email})`);
  await expect(results).toHaveCount(2);
  await expect(results).toContainText(["Recording", "Rehearsal"]);
  await person.selectOption(`Nina (${nina.email})`);
  await expect(results).toHaveCount(3);
  const answer = dialog.getByLabel("My answer");
  await answer.selectOption("Not coming");
  await expect(results).toHaveCount(1);
  await expect(results).toContainText("5 Jan 2027");
  await answer.selectOption("No answer yet");
  await expect(results).toContainText(["Solo practice", "Recording", "Tue 29 Dec"]);
});
