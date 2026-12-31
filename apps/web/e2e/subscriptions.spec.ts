import { expect, type Page } from "@playwright/test";

import { required } from "../src/api/client";
import { eventOn, openBand } from "./band";
import { openFeed } from "./feed";
import { logIn } from "./people";
import { test } from "./test";

const TUESDAY = "Tuesday 29 December";

async function subscribe(page: Page, address: string) {
  await page.goto("/settings");
  await page.getByRole("button", { name: "Subscribe to a calendar" }).click();
  const dialog = page.getByRole("dialog", { name: "Subscribe to a calendar" });
  await dialog.getByLabel("Address").fill(address);
  await dialog.getByLabel("Name").fill("University");
  await dialog.getByRole("button", { name: "Subscribe" }).click();
  return dialog;
}

function subscription(page: Page) {
  return page.getByRole("region", { name: "Subscribed calendars" }).getByRole("button", {
    name: "University",
  });
}

async function subscribeAndOpen(page: Page, address: string) {
  await expect(await subscribe(page, address)).toBeHidden();
  await subscription(page).click();
  return page.getByRole("dialog", { name: "University" });
}

test("a subscribed calendar shows its events and cannot be edited", async ({ page }) => {
  using feed = await openFeed();
  await openBand(page);
  const dialog = await subscribe(page, `${feed.address}/login`);
  await expect(dialog).toContainText("There is no calendar at this address.");
  await dialog.getByLabel("Address").fill("http://10.0.0.1/timetable.ics");
  await dialog.getByRole("button", { name: "Subscribe" }).click();
  await expect(dialog).toContainText("Hytte cannot load this address.");
  await dialog.getByLabel("Address").fill(`${feed.address}/large.ics`);
  await dialog.getByRole("button", { name: "Subscribe" }).click();
  await expect(dialog).toContainText("This calendar is larger than 5 MB.");
  await dialog.getByLabel("Address").fill(`${feed.address}/timetable.ics`);
  await dialog.getByRole("button", { name: "Subscribe" }).click();
  await expect(dialog).toBeHidden();
  await expect(subscription(page)).toContainText("Loaded");

  await page.goto("/?view=agenda");
  await eventOn(page, TUESDAY, "Statistics").click();
  const event = page.getByRole("dialog", { name: "Statistics" });
  await expect(event).toContainText("Room 204");
  await expect(event).toContainText("University");
  await expect(event.getByRole("button", { name: "Edit" })).toBeHidden();
  await expect(event.getByRole("button", { name: "Delete" })).toBeHidden();
});

test("a subscription says how many events are missing", async ({ page }) => {
  using feed = await openFeed();
  await openBand(page);
  await expect(await subscribe(page, `${feed.address}/partial.ics`)).toBeHidden();
  await expect(subscription(page)).toContainText("Events that Hytte cannot read: 1");
});

test("a project sees only busy times until the owner shows the details", async ({ page }) => {
  using feed = await openFeed();
  const { addMember } = await openBand(page);
  const oskar = await addMember("Oskar", "viewer");
  const dialog = await subscribeAndOpen(page, `${feed.address}/timetable.ics`);
  const band = dialog.getByRole("combobox", { name: "Band" });
  await expect(band).toHaveValue("none");
  await expect(band.getByRole("option", { name: "Edit" })).toHaveCount(0);
  await band.selectOption("Busy times");
  await expect(band).toHaveValue("busy");

  await page.goto("/?view=agenda");
  await expect(eventOn(page, TUESDAY, "Statistics")).toHaveCount(1);
  await expect(eventOn(page, TUESDAY, "Busy")).toHaveCount(0);

  await page.goto("/settings");
  await page.getByRole("button", { name: "Log out" }).click();
  await logIn(page, oskar);
  await page.getByRole("link", { name: "Agenda" }).click();
  await expect(eventOn(page, TUESDAY, "Busy")).toBeVisible();
  await expect(page.getByText("Statistics")).toHaveCount(0);
});

test("a subscription is renamed and deleted", async ({ page }) => {
  using feed = await openFeed();
  await openBand(page);
  const dialog = await subscribeAndOpen(page, `${feed.address}/timetable.ics`);
  await dialog.getByLabel("Name").fill("Campus");
  await dialog.getByRole("button", { name: "Save" }).click();
  await expect(dialog).toBeHidden();

  const campus = page.getByRole("main").getByRole("button", { name: "Campus" });
  await campus.click();
  await page.getByRole("button", { name: "Delete subscription" }).click();
  await page
    .getByRole("dialog", { name: "Delete Campus?" })
    .getByRole("button", { name: "Delete subscription" })
    .click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(campus).toBeHidden();
  await page.goto("/?view=agenda");
  await expect(eventOn(page, TUESDAY, "Rehearsal")).toBeVisible();
  await expect(page.getByText("Statistics")).toHaveCount(0);
});

test("a subscribed calendar is managed in the settings and removed from projects", async ({
  page,
}) => {
  using feed = await openFeed();
  const { api, project } = await openBand(page);
  const settings = await subscribeAndOpen(page, `${feed.address}/timetable.ics`);
  const band = settings.getByRole("combobox", { name: "Band" });
  await band.selectOption("Details");
  await expect(band).toHaveValue("details");

  const projects = await required(api.GET("/projects"));
  const personal = projects.find(({ kind }) => kind === "personal");
  await page.goto(`/projects/${personal?.id}`);
  const university = page.getByRole("main").getByRole("button", { name: "University" });
  await university.click();
  const calendar = page.getByRole("dialog", { name: "Edit University" });
  await expect(calendar.getByRole("link", { name: "Open settings" })).toBeVisible();
  await expect(calendar.getByRole("link", { name: "Choose where it is shown" })).toBeVisible();
  await expect(calendar.getByRole("button", { name: "Delete calendar" })).toBeHidden();
  await expect(calendar.getByRole("button", { name: "Remove from project" })).toBeHidden();

  await page.goto(`/projects/${project.id}`);
  await university.click();
  await calendar.getByRole("button", { name: "Remove from project" }).click();
  await page
    .getByRole("dialog", { name: "Remove University from the project?" })
    .getByRole("button", { name: "Remove from project" })
    .click();
  await expect(university).toBeHidden();
  await expect(page.getByText("The trash is empty.")).toBeVisible();
});
