import type { Page } from "@playwright/test";

import { required } from "../src/api/client";
import { eventOn, openAgenda } from "./band";
import { createPerson, logIn } from "./people";
import { expect, test } from "./test";

async function openEditor(page: Page) {
  const band = await openAgenda(page);
  const editor = page.getByRole("dialog", { name: "New event" });

  async function create(sentence: string) {
    await page.getByRole("button", { name: "New event" }).click();
    await editor.getByLabel("Title").fill(sentence);
  }

  return { ...band, editor, create };
}

async function edit(page: Page, day: string, name: string) {
  await eventOn(page, day, name).click();
  await page.getByRole("dialog", { name }).getByRole("button", { name: "Edit" }).click();
  const editor = page.getByRole("dialog", { name: "Edit event" });
  await expect(editor).toBeFocused();
  return editor;
}

async function close(page: Page, name: string) {
  const sheet = page.getByRole("dialog", { name });
  await sheet.getByRole("button", { name: "Close" }).click();
  await expect(sheet).toBeHidden();
}

test("a typed sentence becomes an event that can be undone", async ({ page }) => {
  const { editor, create } = await openEditor(page);
  await create("Coffee with Mira tue 15:00-16:30");
  await expect(editor.getByLabel("Starts")).toHaveValue("2037-12-29T15:00");
  await expect(editor.getByLabel("Ends")).toHaveValue("2037-12-29T16:30");
  await editor.getByLabel("Place").fill("Café Nord");
  await editor.getByLabel("Place").press("Enter");
  await expect(editor).toBeHidden();
  await expect(eventOn(page, "Tuesday 29 December", "Coffee with Mira")).toContainText("Café Nord");
  await page.getByRole("button", { name: "Undo" }).click();
  await expect(page.getByRole("link", { name: "Coffee with Mira" })).toHaveCount(0);
});

test("a corrected sentence moves the event along", async ({ page }) => {
  const { editor, create } = await openEditor(page);
  await create("Lunch");
  await expect(editor.getByRole("checkbox", { name: "All day" })).toBeChecked();
  await editor.getByLabel("Title").fill("Lunch friday at 12");
  await expect(editor.getByLabel("Starts")).toHaveValue("2038-01-01T12:00");
  await editor.getByLabel("Starts").fill("2038-01-02T13:00");
  await expect(editor.getByLabel("Ends")).toHaveValue("2038-01-02T14:00");
  await editor.getByLabel("Title").fill("Lunches friday at 12");
  await expect(editor.getByLabel("Starts")).toHaveValue("2038-01-02T13:00");
  await editor.getByRole("button", { name: "Cancel" }).click();
  await expect(editor).toBeHidden();
});

test("an event that lasts several days", async ({ page }) => {
  const { editor, create } = await openEditor(page);
  await create("Skiing monday");
  await editor.getByLabel("Ends").fill("2037-12-30");
  await editor.getByRole("button", { name: "Add event" }).click();
  await eventOn(page, "Monday 28 December", "Skiing").click();
  await expect(page.getByRole("dialog", { name: "Skiing" })).toContainText("Wednesday 30 December");
});

test("a repeated event ends after a number of times", async ({ page }) => {
  const { editor, create } = await openEditor(page);
  await create("Yoga tomorrow");
  await editor.getByLabel("Repeats").selectOption("Every day");
  await editor.getByLabel("Until").selectOption("A number of times");
  await editor.getByLabel("How many times").fill("3");
  await editor.getByRole("button", { name: "Add event" }).click();
  await expect(editor).toBeHidden();
  await expect(eventOn(page, "Tuesday 29 December", "Yoga")).toBeVisible();
  await expect(page.getByRole("main").getByRole("link", { name: "Yoga" })).toHaveCount(3);
});

test("a repeated event ends on a date", async ({ page }) => {
  const { editor, create } = await openEditor(page);
  await create("Yoga monday");
  await editor.getByLabel("Repeats").selectOption("Every week");
  await editor.getByLabel("Until").selectOption("A date");
  await editor.getByLabel("Last day").fill("2038-01-11");
  await editor.getByRole("button", { name: "Add event" }).click();
  await expect(editor).toBeHidden();
  await expect(eventOn(page, "Monday 11 January", "Yoga")).toBeVisible();
  await expect(page.getByRole("main").getByRole("link", { name: "Yoga" })).toHaveCount(3);
});

test("one occurrence is renamed and moved", async ({ page }) => {
  await openAgenda(page);
  const editor = await edit(page, "Tuesday 5 January", "Rehearsal");
  await editor.getByLabel("Title").fill("Dress run");
  await editor.getByLabel("Starts").fill("2038-01-06T18:00");
  await editor.getByRole("button", { name: "Save" }).click();
  await page.getByRole("button", { name: "Only this one" }).click();

  const sheet = page.getByRole("dialog", { name: "Dress run" });
  await expect(sheet).toContainText("Wednesday 6 January");
  await expect(sheet).toContainText("18:00 – 20:30");
  await close(page, "Dress run");
  await expect(eventOn(page, "Tuesday 29 December", "Rehearsal")).toBeVisible();
  await expect(eventOn(page, "Tuesday 5 January", "Rehearsal")).toBeHidden();
  await expect(eventOn(page, "Tuesday 12 January", "Rehearsal")).toBeVisible();
});

test("this and all later occurrences move to another day", async ({ page }) => {
  await openAgenda(page);
  const editor = await edit(page, "Tuesday 5 January", "Rehearsal");
  await editor.getByLabel("Starts").fill("2038-01-07T19:00");
  await editor.getByRole("button", { name: "Save" }).click();
  await page.getByRole("button", { name: "This and all later ones" }).click();
  await expect(page.getByRole("dialog", { name: "Rehearsal" })).toContainText("Thursday 7 January");
  await close(page, "Rehearsal");
  await expect(eventOn(page, "Tuesday 29 December", "Rehearsal")).toBeVisible();
  await expect(eventOn(page, "Thursday 14 January", "Rehearsal")).toBeVisible();
  await expect(eventOn(page, "Tuesday 12 January", "Rehearsal")).toBeHidden();
});

test("all occurrences move, the earlier ones too", async ({ page }) => {
  await openAgenda(page);
  const editor = await edit(page, "Tuesday 5 January", "Rehearsal");
  await editor.getByLabel("Starts").fill("2038-01-06T20:00");
  await editor.getByRole("button", { name: "Save" }).click();
  await page.getByRole("button", { name: "All of them" }).click();
  await expect(page.getByRole("dialog", { name: "Rehearsal" })).toContainText(
    "Wednesday 6 January",
  );
  await close(page, "Rehearsal");
  await expect(eventOn(page, "Wednesday 30 December", "Rehearsal")).toContainText("20:00");
  await expect(eventOn(page, "Tuesday 29 December", "Rehearsal")).toBeHidden();
});

test("a changed pattern applies to more than one occurrence", async ({ page }) => {
  await openAgenda(page);
  const editor = await edit(page, "Tuesday 5 January", "Rehearsal");
  await editor.getByLabel("Repeats").selectOption("Every 2 weeks");
  await editor.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("button", { name: "Only this one" })).toBeHidden();
  await page.getByRole("button", { name: "This and all later ones" }).click();
  await expect(page.getByRole("dialog", { name: "Rehearsal" })).toContainText("Every 2 weeks");
  await close(page, "Rehearsal");
  await expect(eventOn(page, "Tuesday 29 December", "Rehearsal")).toBeVisible();
  await expect(eventOn(page, "Tuesday 12 January", "Rehearsal")).toBeHidden();
  await expect(eventOn(page, "Tuesday 19 January", "Rehearsal")).toBeVisible();
});

test("an event moves to a calendar of another project", async ({ page }) => {
  const { api } = await openAgenda(page);
  const choir = await required(api.POST("/projects", { body: { name: "Choir" } }));
  await api.POST("/projects/{id}/calendars", {
    params: { path: { id: choir.id } },
    body: { name: "Concerts", color: "#2f9e5c" },
  });
  const editor = await edit(page, "Monday 28 December", "Recording");
  await editor.getByText("Concerts").click();
  await editor.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("dialog", { name: "Recording" })).toContainText("ConcertsChoir");
});

test("an event is only for some people", async ({ page }) => {
  const { addMember } = await openAgenda(page);
  await addMember("Oskar", "editor");
  const editor = await edit(page, "Monday 28 December", "Recording");
  await editor.getByText("Some people").click();
  await editor.getByText("Oskar").click();
  await editor.getByRole("button", { name: "Save" }).click();
  const guests = page.getByRole("dialog", { name: "Recording" }).getByRole("listitem");
  await expect(guests.filter({ hasText: "Nina" })).toBeVisible();
  await expect(guests.filter({ hasText: "Oskar" })).toBeHidden();
});

test("without a calendar the editor leads to a project", async ({ page }) => {
  await page.goto("/login");
  await logIn(page, await createPerson("Nina"));
  await page.getByRole("button", { name: "New event" }).click();
  await page.getByRole("link", { name: "Open Personal" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Personal" })).toBeVisible();
  await expect(page.getByRole("dialog")).toBeHidden();
});

test("a German sentence is understood", async ({ page }) => {
  const { api } = await openAgenda(page);
  await api.PATCH("/auth/me", { body: { language: "de" } });
  await page.reload();
  await page.getByRole("button", { name: "Neuer Termin" }).click();
  await page.getByLabel("Titel").fill("So wie immer am Freitag um 9 Uhr");
  await expect(page.getByLabel("Beginnt")).toHaveValue("2038-01-01T09:00");
  await page.getByRole("button", { name: "Hinzufügen" }).click();
  await expect(eventOn(page, "Freitag, 1. Januar", "So wie immer")).toBeVisible();
});

test("a double click on an event opens the editor", async ({ page }) => {
  await openAgenda(page);
  await eventOn(page, "Tuesday 29 December", "Rehearsal").dblclick();
  const editor = page.getByRole("dialog", { name: "Edit event" });
  await expect(editor.getByLabel("Title")).toHaveValue("Rehearsal");
});
