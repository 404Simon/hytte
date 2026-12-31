import type { Page } from "@playwright/test";

import { openAgenda } from "./band";
import { expect, test } from "./test";

async function openSidebar(page: Page) {
  const band = await openAgenda(page);
  const sidebar = page.getByRole("complementary", { name: "Projects and calendars" });
  const button = page.getByRole("button", { name: "Projects and calendars" });
  await expect(sidebar).toBeHidden();
  await button.click();
  await expect(sidebar).toBeInViewport({ ratio: 1 });
  return {
    ...band,
    sidebar,
    button,
    calendar: page.getByRole("button", { name: "Back to the calendar" }),
    recording: page.getByText("Recording").first(),
  };
}

async function drag(page: Page, path: number[]) {
  const calendar = page.getByRole("button", { name: "Back to the calendar" });
  const touch = { pointerType: "touch", clientY: 400 };
  const [start = 0, ...moves] = path;
  await calendar.dispatchEvent("pointerdown", { ...touch, clientX: start });
  for (const clientX of moves) {
    await calendar.dispatchEvent("pointermove", { ...touch, clientX });
  }
  await calendar.dispatchEvent("pointerup", touch);
}

test("a calendar is hidden while the calendar stays in view", async ({ page }) => {
  const { sidebar, button, calendar, recording } = await openSidebar(page);
  await expect(recording).toBeVisible();
  await sidebar.getByRole("checkbox", { name: "Rehearsals" }).click();
  await expect(recording).toBeHidden();
  await calendar.click({ position: { x: 20, y: 300 } });
  await expect(sidebar).toBeHidden();
  await expect(button).toHaveAccessibleName(/some calendars are hidden/);
  await button.click();
  await sidebar.getByRole("checkbox", { name: "Rehearsals" }).click();
  await expect(recording).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(button).not.toHaveAccessibleName(/some calendars are hidden/);
});

test("with reduced motion the whole sidebar hides at once", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const { sidebar } = await openSidebar(page);
  const checkbox = await sidebar.getByRole("checkbox", { name: "Rehearsals" }).elementHandle();
  await page.keyboard.press("Escape");
  const visibility = await checkbox.evaluate(async (input) => {
    const aside = input.closest("aside") ?? input;
    while (getComputedStyle(aside).visibility === "visible") {
      await new Promise(requestAnimationFrame);
    }
    return getComputedStyle(input).visibility;
  });
  expect(visibility).toBe("hidden");
});

test("a project opens from the sidebar and going back returns to it", async ({ page }) => {
  const { sidebar } = await openSidebar(page);
  await sidebar.getByRole("link", { name: "Band" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Band" })).toBeVisible();
  await expect(sidebar).toBeHidden();
  await page.goBack();
  await expect(sidebar).toBeVisible();
  await page.goBack();
  await expect(sidebar).toBeHidden();
  await expect(page).toHaveURL(/view=agenda/);
});

test("escape closes the sidebar and returns the focus", async ({ page }) => {
  const { sidebar, button } = await openSidebar(page);
  await expect(sidebar).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(sidebar).toBeHidden();
  await expect(button).toBeFocused();
});

test("escape closes a dialog before the sidebar", async ({ page }) => {
  const { sidebar } = await openSidebar(page);
  await sidebar.getByRole("button", { name: "New project" }).click();
  const dialog = page.getByRole("dialog", { name: "New project" });
  await expect(dialog).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(sidebar).toBeVisible();
});

test("dragging the calendar back closes the sidebar", async ({ page }) => {
  const { sidebar } = await openSidebar(page);
  await drag(page, [380, 250, 340]);
  await expect(sidebar).toBeInViewport({ ratio: 1 });
  await drag(page, [380, 300, 200]);
  await expect(sidebar).toBeHidden();
});
