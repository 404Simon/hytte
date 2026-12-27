import type { Page } from "@playwright/test";

import { eventOn, openBand } from "./band";
import { at, googleOf } from "./google";
import { ADMIN, apiOf, uniqueEmail } from "./people";
import { expect, test } from "./test";

const TUESDAY = "Tuesday 29 December";

test.beforeAll(async () => {
  const admin = await apiOf(ADMIN);
  await admin.PUT("/admin/google", { body: { clientId: "hytte", clientSecret: "secret" } });
});

async function connect(page: Page, email: string) {
  await page.goto("/settings");
  await page.getByRole("button", { name: "Connect a Google account" }).click();
  await page.getByLabel("Email").fill(email);
  await page.getByRole("button", { name: "Allow" }).click();
}

async function showPrivateCalendar(page: Page, email: string) {
  await connect(page, email);
  const dialog = page.getByRole("dialog", { name: "Google" });
  await expect(dialog).toContainText(email);
  const calendar = dialog.getByRole("checkbox", { name: "Private" });
  await expect(calendar).not.toBeChecked();
  await calendar.press("Space");
  await expect(calendar).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

test("a Google event is shown and edited", async ({ page }) => {
  const email = uniqueEmail("nina");
  const google = googleOf(email);
  await google.add({ id: "lecture", summary: "Statistics", start: at("10:00"), end: at("12:00") });
  await openBand(page);
  await showPrivateCalendar(page, email);

  await page.goto("/?view=agenda");
  await eventOn(page, TUESDAY, "Statistics").click();
  const event = page.getByRole("dialog", { name: "Statistics" });
  await event.getByRole("button", { name: "Edit" }).click();
  const editor = page.getByRole("dialog", { name: "Edit event" });
  await editor.getByLabel("Title").fill("Algebra");
  await editor.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("dialog", { name: "Algebra" })).toBeVisible();
  await expect.poll(google.events).toContain("Algebra");
});

test("an invitation from Google is answered in the inbox", async ({ page }) => {
  const email = uniqueEmail("nina");
  const google = googleOf(email);
  await google.add({
    id: "dinner",
    summary: "Dinner",
    start: at("19:00"),
    end: at("22:00"),
    organizer: { email: "oskar@example.org" },
    attendees: [{ email, self: true, responseStatus: "needsAction" }],
  });
  await openBand(page);
  await showPrivateCalendar(page, email);

  await page.goto("/inbox");
  const invitation = page.getByRole("listitem").filter({ hasText: "Dinner" });
  await invitation.getByRole("button", { name: "I’m in", exact: true }).click();
  await expect(invitation).toBeHidden();
  await expect.poll(google.events).toContain("accepted");

  await page.goto("/?view=agenda");
  await eventOn(page, TUESDAY, "Dinner").click();
  const event = page.getByRole("dialog", { name: "Dinner" });
  await expect(event.getByRole("button", { name: "I’m in", exact: true })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(event.getByRole("button", { name: "Edit" })).toBeHidden();
});

test("a Google calendar can be edited from a shared project", async ({ page }) => {
  const email = uniqueEmail("nina");
  await openBand(page);
  await showPrivateCalendar(page, email);
  await page
    .getByRole("region", { name: "Subscribed calendars" })
    .getByRole("button", { name: "Private" })
    .click();
  const access = page
    .getByRole("dialog", { name: "Private" })
    .getByRole("combobox", { name: "Band" });
  await access.selectOption("Edit");
  await expect(access).toHaveValue("edit");
  await page.reload();
  await page
    .getByRole("region", { name: "Subscribed calendars" })
    .getByRole("button", { name: "Private" })
    .click();
  await expect(access).toHaveValue("edit");
});

test("an account without access to its calendars is explained", async ({ page }) => {
  await openBand(page);
  await connect(page, uniqueEmail("careless"));
  await expect(page.getByRole("main")).toContainText("tick every box");
  await page.getByRole("link", { name: "Back to the settings" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Settings" })).toBeVisible();
});

test("disconnecting an account removes its calendars", async ({ page }) => {
  const email = uniqueEmail("nina");
  await openBand(page);
  await showPrivateCalendar(page, email);
  const accounts = page.getByRole("region", { name: "Google" });
  await accounts.getByRole("button", { name: email }).click();
  await page.getByRole("button", { name: "Disconnect account" }).click();
  await page
    .getByRole("dialog", { name: `Disconnect ${email}?` })
    .getByRole("button", { name: "Disconnect account" })
    .click();
  await expect(accounts.getByRole("button", { name: email })).toBeHidden();
  await expect(page.getByRole("region", { name: "Subscribed calendars" })).not.toContainText(
    "Private",
  );
});
