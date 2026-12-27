import type { Page } from "@playwright/test";

import { openBand } from "./band";
import { switchTo } from "./people";
import { expect, test } from "./test";

async function openSidebar(page: Page) {
  const band = await openBand(page);
  await band.addCalendar("Concerts");
  const sidebar = page.getByRole("complementary");
  const project = sidebar.getByRole("region", { name: "Band" });
  const calendars = project.getByRole("listitem");
  await expect(calendars).toHaveText(["Rehearsals", "Concerts"]);
  return {
    ...band,
    sidebar,
    project,
    calendars,
    rehearsals: project.getByRole("checkbox", { name: "Rehearsals" }),
    concerts: project.getByRole("checkbox", { name: "Concerts" }),
    recording: page.getByRole("main").getByText("Recording"),
  };
}

test("a folded project keeps its calendars shown", async ({ page }) => {
  const { project, calendars, recording } = await openSidebar(page);
  const fold = project.getByRole("button", { name: "Calendars of Band" });
  await fold.click();
  await expect(calendars).toHaveCount(0);
  await page.reload();
  await expect(recording).toBeVisible();
  await expect(calendars).toHaveCount(0);
  await fold.click();
  await expect(calendars).toHaveCount(2);
});

test("a project hides and shows all its calendars", async ({ page }) => {
  const { project, rehearsals, concerts, recording } = await openSidebar(page);
  const show = project.getByRole("button", { name: "Show Band" });
  await expect(show).toBeHidden();
  await project.getByRole("link", { name: "Band" }).hover();
  await show.click();
  await expect(rehearsals).not.toBeChecked();
  await expect(concerts).not.toBeChecked();
  await expect(recording).toBeHidden();
  await show.click();
  await expect(rehearsals).toBeChecked();
  await expect(concerts).toBeChecked();
  await expect(recording).toBeVisible();
});

test("a double click shows only one calendar, another one shows all", async ({ page }) => {
  const { rehearsals, concerts, recording } = await openSidebar(page);
  await concerts.dblclick();
  await expect(concerts).toBeChecked();
  await expect(rehearsals).not.toBeChecked();
  await expect(recording).toBeHidden();
  await rehearsals.dblclick();
  await expect(rehearsals).toBeChecked();
  await expect(concerts).not.toBeChecked();
  await expect(recording).toBeVisible();
  await rehearsals.dblclick();
  await expect(rehearsals).toBeChecked();
  await expect(concerts).toBeChecked();
  await expect(recording).toBeVisible();
});

test("a double click works before the button is released", async ({ page }) => {
  const { rehearsals, concerts } = await openSidebar(page);
  await rehearsals.click();
  await page.mouse.down({ clickCount: 2 });
  await expect(rehearsals).toBeChecked();
  await expect(concerts).not.toBeChecked();
  await page.mouse.up({ clickCount: 2 });
});

test("a project is hidden from the sidebar and the calendar", async ({ page }) => {
  const { nina, project, recording } = await openSidebar(page);
  await project.getByRole("link", { name: "Band" }).click();
  const shown = page.getByRole("checkbox", { name: "Show in the sidebar and calendar" });
  await shown.press("Space");
  await expect(project).toBeHidden();
  await switchTo(page, nina);
  await expect(page.getByRole("region", { name: "Personal" })).toBeVisible();
  await expect(project).toBeHidden();
  await expect(recording).toBeHidden();
  await page.getByRole("link", { name: "Settings" }).click();
  await page.getByRole("link", { name: "Band" }).click();
  await shown.press("Space");
  await expect(project).toBeVisible();
  await page.getByRole("link", { name: "hytte" }).click();
  await expect(recording).toBeVisible();
});

test("a calendar is dragged to another place", async ({ page }) => {
  const { nina, calendars, rehearsals, concerts } = await openSidebar(page);
  await concerts.hover();
  await calendars.getByRole("button", { name: "Move Concerts" }).hover();
  await page.mouse.down();
  const target = await rehearsals.boundingBox();
  await page.mouse.move(target?.x ?? 0, target?.y ?? 0, { steps: 10 });
  await page.mouse.up();
  await expect(calendars).toHaveText(["Concerts", "Rehearsals"]);
  await switchTo(page, nina);
  await expect(calendars).toHaveText(["Concerts", "Rehearsals"]);
});

test("a project is moved with the keyboard", async ({ page }) => {
  const { nina, sidebar } = await openSidebar(page);
  const projects = sidebar.getByRole("heading");
  await expect(projects).toHaveText(["Personal", "Band"]);
  await sidebar.getByRole("button", { name: "Move Band" }).focus();
  await page.keyboard.press("Space");
  await expect(sidebar.getByRole("status")).toContainText(["Band, position 2"]);
  await page.keyboard.press("ArrowUp");
  await expect(sidebar.getByRole("status")).toContainText(["Band, position 1"]);
  await page.keyboard.press("Space");
  await expect(projects).toHaveText(["Band", "Personal"]);
  await switchTo(page, nina);
  await expect(projects).toHaveText(["Band", "Personal"]);
});
