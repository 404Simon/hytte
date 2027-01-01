import type { Page } from "@playwright/test";

import { eventOn, openBand } from "./band";
import { at, googleOf } from "./google";
import { ADMIN, apiOf, logIn, uniqueEmail } from "./people";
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
  const saved = page.waitForResponse(
    (response) => response.request().method() === "POST" && response.url().endsWith("/calendars"),
  );
  await calendar.press("Space");
  await expect(calendar).toBeChecked();
  expect((await saved).ok()).toBe(true);
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

async function editLecture(page: Page) {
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
  await expect(editor).toBeFocused();
  return { google, event, editor };
}

test("a Google event is shown and edited", async ({ page }) => {
  const { google, editor } = await editLecture(page);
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
    organizer: { email: "oskar@example.org", displayName: "Oskar" },
    description: "See https://example.org/menu.",
    htmlLink: "https://calendar.google.com/event?eid=1",
    hangoutLink: "https://meet.google.com/abc",
    attendees: [
      { email, self: true, responseStatus: "needsAction" },
      { email: "oskar@example.org", displayName: "Oskar", responseStatus: "accepted" },
      { email: "mira@example.org", responseStatus: "declined" },
    ],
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
  await expect(event.getByRole("listitem").filter({ hasText: "Oskar" })).toContainText([
    "Coming",
    "Organized by Oskar",
  ]);
  for (const [name, url] of [
    ["Join video call", "https://meet.google.com/abc"],
    ["https://example.org/menu", "https://example.org/menu"],
    ["Open in Google Calendar", "https://calendar.google.com/event?eid=1"],
  ] as const) {
    await expect(event.getByRole("link", { name })).toHaveAttribute("href", url);
  }
  await expect(event.getByRole("listitem").filter({ hasText: "mira@example.org" })).toContainText(
    "Not coming",
  );
  await expect(event.getByRole("button", { name: "I’m in", exact: true })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(event.getByRole("button", { name: "Edit" })).toBeHidden();
});

test("a Google calendar can be edited from a shared project", async ({ page, browser }) => {
  const email = uniqueEmail("nina");
  const { addMember } = await openBand(page);
  const mira = await addMember("Mira", "editor");
  await googleOf(email).add({
    id: "lecture",
    summary: "Statistics",
    start: at("10:00"),
    end: at("12:00"),
    organizer: { email: "team@example.org", displayName: "Team" },
    attendees: [
      { email: mira.email, responseStatus: "accepted" },
      { email: "oskar@example.org", displayName: "Oskar", responseStatus: "declined" },
    ],
  });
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

  const theirs = await (await browser.newContext()).newPage();
  await theirs.clock.setFixedTime("2037-12-26T12:00:00Z");
  await theirs.goto("/login");
  await logIn(theirs, mira);
  await expect(theirs.getByRole("heading", { level: 1 })).toContainText("December");
  await theirs.goto("/?view=agenda");
  await eventOn(theirs, TUESDAY, "Statistics").click();
  const event = theirs.getByRole("dialog", { name: "Statistics" });
  await expect(event).toContainText("Organized by Team");
  await expect(event.getByRole("listitem").filter({ hasText: "Mira" })).toContainText(["Coming"]);
  await expect(event.getByRole("listitem").filter({ hasText: "Oskar" })).toContainText(
    "Not coming",
  );
  await event.getByRole("button", { name: "Edit" }).click();
  await expect(
    theirs.getByRole("dialog", { name: "Edit event" }).getByRole("list", { name: "Guests" }),
  ).toContainText("oskar@example.org");
  await theirs.context().close();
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

test("calendars switch at once while Google is slow", async ({ page }) => {
  await openBand(page);
  await connect(page, uniqueEmail("nina"));
  const answer = Promise.withResolvers<void>();
  await page.route("**/google/accounts/*/calendars", async (route) => {
    if (route.request().method() === "POST") await answer.promise;
    await route.continue();
  });
  const calendars = ["Private", "Team", "Holidays"].map((name) =>
    page.getByRole("checkbox", { name }),
  );
  for (const calendar of calendars) {
    await calendar.press("Space");
    await expect(calendar).toBeChecked();
  }
  const [first, ...others] = calendars;
  await first?.press("Space");
  answer.resolve();
  const subscriptions = page.getByRole("region", { name: "Subscribed calendars" });
  await page.keyboard.press("Escape");
  await expect(subscriptions.getByRole("listitem")).toHaveCount(others.length);
  await expect(subscriptions.getByRole("button", { name: "Private" })).toBeHidden();
});

test("an event with guests only moves within its Google account", async ({ page }) => {
  const email = uniqueEmail("nina");
  const google = googleOf(email);
  await google.add({
    id: "lunch",
    summary: "Lunch",
    start: at("12:00"),
    end: at("13:00"),
    attendees: [{ email: "mira@example.org", responseStatus: "accepted" }],
  });
  await openBand(page);
  await showPrivateCalendar(page, email);

  await page.goto("/?view=agenda");
  await eventOn(page, TUESDAY, "Lunch").click();
  await page.getByRole("button", { name: "Edit" }).click();
  const editor = page.getByRole("dialog", { name: "Edit event" });
  await editor.getByRole("radio", { name: "Rehearsals" }).press("Space");
  await editor.getByRole("button", { name: "Save" }).click();
  await expect(editor.getByRole("alert")).toContainText("the same Google account");
});

test("guests and a video call are added to a Google event", async ({ page }) => {
  const { google, event, editor } = await editLecture(page);
  const guest = editor.getByRole("combobox", { name: "Guests" });
  await guest.fill("mira@example.org");
  await guest.press("Enter");
  await guest.fill("lena@example.org");
  await editor.getByRole("button", { name: "Add guest" }).click();
  await editor.getByRole("button", { name: "Remove lena@example.org" }).click();
  await guest.fill("Oskar@example.org");
  await editor.getByRole("checkbox", { name: "Google Meet video call" }).press("Space");
  await editor.getByRole("button", { name: "Save" }).click();

  for (const invited of ["mira@example.org", "oskar@example.org"]) {
    await expect(event.getByRole("listitem").filter({ hasText: invited })).toContainText(
      "No answer yet",
    );
  }
  await expect(event).not.toContainText("lena@example.org");
  await expect(event.getByRole("link", { name: "Join video call" })).toBeVisible();
  await expect.poll(google.events).toContain("oskar@example.org");
});

test("guests are only offered for the own Google calendars", async ({ page }) => {
  const email = uniqueEmail("nina");
  await openBand(page);
  await showPrivateCalendar(page, email);
  await page.goto("/?view=agenda");
  await page.getByRole("button", { name: "New event" }).click();
  const editor = page.getByRole("dialog", { name: "New event" });
  const guest = editor.getByRole("combobox", { name: "Guests" });
  await editor.getByRole("textbox", { name: "Title" }).fill("Picnic");
  await editor.getByRole("radio", { name: "Private" }).press("Space");
  await guest.fill("mira@example.org");
  await editor.getByRole("radio", { name: "Rehearsals" }).press("Space");
  await expect(guest).toBeHidden();
  await editor.getByRole("button", { name: "Add event" }).click();
  await expect(page.getByText("Added to Rehearsals")).toBeVisible();
});

test("a login from the app leads back to the app", async ({ page }) => {
  await page.goto("/connect-google?state=app.secret&code=4%2F0A");
  await expect(page.getByRole("link", { name: "Open the Hytte app" })).toHaveAttribute(
    "href",
    "hytte://connect-google?state=app.secret&code=4%2F0A",
  );
});
