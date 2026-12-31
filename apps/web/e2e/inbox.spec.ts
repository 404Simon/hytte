import type { Page } from "@playwright/test";

import { newEventId } from "../src/api/event-id";
import { asDay } from "../src/time/days";
import { openBand, timed } from "./band";
import { inviteToProject } from "./people";
import { expect, test } from "./test";

function picnicOn(day: string) {
  return {
    span: timed(day, "13:00", "15:00"),
    repeat: { rule: "FREQ=WEEKLY", end: { kind: "never" } },
  } as const;
}

async function openInvitation(page: Page) {
  const band = await openBand(page);
  const { api } = await band.addMember("Oskar", "editor");
  const inbox = page.getByRole("link", { name: /^Inbox/ });
  await expect(inbox).toHaveAccessibleName("Inbox");

  const id = newEventId();
  await api.POST("/events", {
    body: {
      id,
      calendarId: band.calendar.id,
      title: "Picnic",
      schedule: picnicOn("2037-12-29"),
      audience: { kind: "chosen", members: [band.nina.id] },
    },
  });
  await expect(inbox).toHaveAccessibleName("Inbox (1)");
  await inbox.click();
  return {
    ...band,
    inbox,
    oskar: api,
    params: { path: { id } },
    invites: page.getByRole("region", { name: "Invites" }),
    news: page.getByRole("region", { name: "News" }).getByRole("listitem"),
  };
}

test("an invited person answers a series and hears about changes", async ({ page }) => {
  const { inbox, invites, news, oskar, params } = await openInvitation(page);
  await expect(invites).toContainText("Oskar invited you");
  await expect(invites).toContainText("Tuesday 29 December, 13:00");
  await expect(invites).toContainText("Every week");
  await invites.getByRole("button", { name: "I’m in" }).click();
  await expect(invites).toContainText("No open invites");

  await oskar.PATCH("/events/{id}", { params, body: { schedule: picnicOn("2037-12-30") } });
  await expect(news).toContainText("Oskar moved Picnic");
  await expect(news).toContainText("Tuesday 29 December, 13:00 → Wednesday 30 December, 13:00");
  await expect(news.getByRole("img", { name: "New" })).toBeVisible();
  await expect(inbox).toHaveAccessibleName("Inbox");
  await news.getByRole("link").click();
  await expect(page.getByRole("dialog", { name: "Picnic" })).toContainText("Wednesday 30 December");
});

test("a cancelled date and a new place are news", async ({ page }) => {
  const { inbox, invites, news, oskar, params } = await openInvitation(page);
  await invites.getByRole("button", { name: "Maybe" }).click();
  await expect(invites).toContainText("No open invites");
  await page.goto("/settings");

  await oskar.PATCH("/events/{id}", { params, body: { location: "Lake" } });
  const date = asDay("2038-01-05");
  await oskar.DELETE("/events/{id}/occurrences/{date}", {
    params: { path: { ...params.path, date } },
  });
  await expect(inbox).toHaveAccessibleName("Inbox (2)");
  await inbox.click();
  await expect(news.filter({ hasText: "changed the place" })).toContainText("No place → Lake");
  await expect(news.filter({ hasText: "cancelled Picnic" })).toContainText("Tuesday 5 January");
  await expect(inbox).toHaveAccessibleName("Inbox");
  await page.reload();
  await expect(news).toHaveCount(2);
  await expect(news.getByRole("img", { name: "New" })).toHaveCount(0);
});

test("the person who invited hears the answer", async ({ page }) => {
  const { addMember, rehearsal } = await openBand(page);
  const oskar = await addMember("Oskar", "viewer");
  await oskar.api.PUT("/events/{id}/answer", {
    params: { path: { id: rehearsal } },
    body: { answer: "no" },
  });
  await page.getByRole("link", { name: "Inbox (1)" }).click();
  await expect(page.getByRole("region", { name: "News" })).toContainText(
    "Oskar can’t come to Rehearsal",
  );
});

test("a postponed project invite waits in the inbox", async ({ page }) => {
  const { nina, api } = await openBand(page);
  await inviteToProject("Choir", nina.email);
  await expect(page.getByRole("dialog")).toContainText("invited you to join Choir");
  await page.keyboard.press("Escape");
  await page.getByRole("link", { name: "Inbox (1)" }).click();
  await page.getByRole("button", { name: "Accept" }).click();
  await expect(page.getByText("No open invites")).toBeVisible();
  const { data = [] } = await api.GET("/projects");
  expect(data.map((project) => project.kind === "shared" && project.name)).toContain("Choir");
});
