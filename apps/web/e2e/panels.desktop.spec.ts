import type { Page } from "@playwright/test";

import { openBand } from "./band";
import { expect, test } from "./test";

async function openPanels(page: Page, width: number) {
  await page.setViewportSize({ width, height: 900 });
  await openBand(page);
  return {
    main: page.getByRole("main"),
    agenda: page.getByRole("complementary", { name: "Up next" }),
    calendars: page.getByRole("checkbox", { name: "Rehearsals" }),
    sidebarButton: page.getByRole("button", { name: "Projects and calendars" }),
    agendaButton: page.getByRole("button", { name: "Up next" }),
  };
}

test("both panels close and open from the same place and stay that way", async ({ page }) => {
  const { agenda, calendars, sidebarButton, agendaButton } = await openPanels(page, 1440);
  const places = [await sidebarButton.boundingBox(), await agendaButton.boundingBox()];
  await expect(agenda).toBeVisible();
  await sidebarButton.click();
  await agendaButton.click();
  await expect(calendars).toBeHidden();
  await expect(agenda).toBeHidden();
  expect([await sidebarButton.boundingBox(), await agendaButton.boundingBox()]).toEqual(places);
  await page.reload();
  await expect(sidebarButton).toHaveAttribute("aria-expanded", "false");
  await expect(agendaButton).toHaveAttribute("aria-expanded", "false");
  await page.keyboard.press("s");
  await page.keyboard.press("d");
  await expect(calendars).toBeVisible();
  await expect(agenda).toBeVisible();
});

test("a narrow window gives the space to the panel opened last", async ({ page }) => {
  const { agenda, calendars, sidebarButton } = await openPanels(page, 900);
  await expect(agenda).toBeVisible();
  await expect(calendars).toBeHidden();
  await sidebarButton.click();
  await expect(calendars).toBeVisible();
  await expect(agenda).toBeHidden();
  await sidebarButton.click();
  await expect(agenda).toBeVisible();
  await sidebarButton.click();
  await page.setViewportSize({ width: 1000, height: 900 });
  await expect(calendars).toBeVisible();
  await expect(agenda).toBeVisible();
});

test("an event opens in place of the agenda", async ({ page }) => {
  const { main, agenda, agendaButton } = await openPanels(page, 1200);
  const place = await agenda.boundingBox();
  const calendar = await main.boundingBox();
  await agenda.getByRole("link", { name: "Recording" }).click();
  const event = page.getByRole("dialog", { name: "Recording" });
  await expect(event).toBeVisible();
  expect(await event.boundingBox()).toEqual(place);
  expect(await main.boundingBox()).toEqual(calendar);
  await expect(agendaButton).toBeHidden();
  await page.keyboard.press("Escape");
  await expect(event).toBeHidden();
  await expect(agendaButton).toBeVisible();
});

test("the agenda opens again after the agenda view", async ({ page }) => {
  const { agenda } = await openPanels(page, 1440);
  for (const view of ["Week", "Month"]) {
    await page.getByRole("link", { name: "Agenda" }).click();
    await expect(agenda).toBeHidden();
    await page.getByRole("link", { name: view }).click();
    await expect(agenda.getByRole("link", { name: "Recording" })).toBeInViewport();
  }
});

test("the agenda shows today until a day is picked in a narrow month", async ({ page }) => {
  const { main, agenda } = await openPanels(page, 1440);
  const first = agenda.getByRole("region").nth(1);
  await page.getByRole("button", { name: "Forward" }).click();
  await expect(first).toHaveAccessibleName("Today");
  await page.goto("/");
  await page.setViewportSize({ width: 900, height: 900 });
  await main.getByRole("button", { name: "Tuesday 8 December" }).click();
  await expect(first).toContainText("Tuesday 8");
  await page.getByRole("button", { name: "Today", exact: true }).click();
  await expect(first).toHaveAccessibleName("Today");
});
