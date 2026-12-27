import type { Page } from "@playwright/test";

import { openAgenda } from "./band";
import { switchTo } from "./people";
import { expect, test } from "./test";

async function allowNotifications(page: Page) {
  await page.addInitScript(() => {
    const subscription = {
      toJSON: () => ({
        endpoint: `https://push.example.org/${crypto.randomUUID()}`,
        keys: { p256dh: btoa("key"), auth: btoa("secret") },
      }),
      unsubscribe: () => {
        localStorage.removeItem("push");
        return Promise.resolve(true);
      },
    };
    Object.defineProperty(Notification, "permission", {
      get: () => localStorage.getItem("push") ?? "default",
    });
    Object.assign(Notification, {
      requestPermission: () => {
        localStorage.setItem("push", "granted");
        return Promise.resolve("granted");
      },
    });
    Object.assign(PushManager.prototype, {
      getSubscription: () =>
        Promise.resolve(localStorage.getItem("push") === null ? null : subscription),
      subscribe: () => Promise.resolve(subscription),
    });
  });
}

test("reminders are turned on and off for a device", async ({ page }) => {
  await allowNotifications(page);
  await openAgenda(page);
  await page.goto("/settings");
  const device = page.getByRole("checkbox", { name: "Show reminders on this device" });
  await expect(device).not.toBeChecked();
  await device.press("Space");
  await expect(device).toBeChecked();
  await page.reload();
  await expect(device).toBeChecked();
  await device.press("Space");
  await expect(device).not.toBeChecked();
  await page.reload();
  await expect(device).not.toBeChecked();
});

for (const answer of ["refuses", "never answers"]) {
  test(`the settings explain a push service that ${answer}`, async ({ page }) => {
    await allowNotifications(page);
    await page.addInitScript((refuses) => {
      Object.assign(PushManager.prototype, {
        getSubscription: () => Promise.resolve(null),
        subscribe: () =>
          new Promise((_, reject) => {
            if (refuses) reject(new DOMException("Registration failed", "AbortError"));
          }),
      });
    }, answer === "refuses");
    await openAgenda(page);
    await page.goto("/settings");
    const device = page.getByRole("checkbox", { name: "Show reminders on this device" });
    await device.press("Space");
    await expect(page.getByText("This browser could not connect to a push service")).toBeVisible({
      timeout: 15_000,
    });
    await expect(device).not.toBeChecked();
  });
}

test("an event follows its calendar until it gets its own reminders", async ({ page }) => {
  const { createToday, project } = await openAgenda(page);
  await createToday("Soundcheck");
  await page.goto(`/projects/${project.id}`);
  await page.getByRole("main").getByRole("button", { name: "Rehearsals" }).click();
  const calendar = page.getByRole("dialog", { name: "Edit Rehearsals" });
  const timed = calendar.getByRole("group", { name: "Remind me of events" });
  await timed.getByRole("checkbox", { name: "1 hour before" }).press("Space");
  await calendar.getByRole("checkbox", { name: "The day before at 18:00" }).press("Space");
  await calendar.getByRole("button", { name: "Save" }).click();
  await expect(calendar).toBeHidden();

  await page.goto("/?view=agenda");
  await page.getByRole("main").getByRole("link", { name: "Soundcheck" }).click();
  const event = page.getByRole("dialog", { name: "Soundcheck" });
  await event.getByRole("button", { name: "1 hour before" }).click();
  const reminders = page.getByRole("dialog", { name: "Reminders" });
  await reminders.getByRole("checkbox", { name: "1 hour before" }).press("Space");
  await reminders.getByRole("button", { name: "Save" }).click();
  await event.getByRole("button", { name: "No reminder" }).click();
  await reminders.getByRole("button", { name: "Same as Rehearsals" }).click();
  await expect(event.getByRole("button", { name: "1 hour before" })).toBeVisible();
});

test("viewers set their own reminders in a calendar", async ({ page }) => {
  const { addMember, project } = await openAgenda(page);
  const oskar = await addMember("Oskar", "viewer");
  await switchTo(page, oskar);
  await expect(page.getByRole("heading", { level: 1 })).toContainText("December");
  await page.goto(`/projects/${project.id}`);
  await page.getByRole("main").getByRole("button", { name: "Rehearsals" }).click();
  const calendar = page.getByRole("dialog", { name: "Rehearsals" });
  await expect(calendar.getByLabel("Name")).toBeHidden();
  await expect(calendar.getByRole("button", { name: "Delete calendar" })).toBeHidden();
  await calendar.getByRole("checkbox", { name: "At the start" }).press("Space");
  await calendar.getByRole("button", { name: "Save" }).click();
  await expect(calendar).toBeHidden();
  await page.getByRole("main").getByRole("button", { name: "Rehearsals" }).click();
  await expect(calendar.getByRole("checkbox", { name: "At the start" })).toBeChecked();
});
