import { openBand } from "./band";
import { expect, test } from "./test";

test("the week shows events at their time", async ({ page }) => {
  const { createToday } = await openBand(page);
  await createToday("Soundcheck");
  await page.getByRole("link", { name: "Week" }).click();
  const today = page.getByRole("region", { name: "Saturday 26 December" });
  await expect(today).toContainText("Soundcheck");
  await expect(today).toContainText("15:00");
  await page.getByRole("button", { name: "Forward" }).click();
  await expect(page.getByRole("main").getByText("Recording")).toBeVisible();
  await page.reload();
  await expect(page.getByRole("main").getByText("Recording")).toBeVisible();
});

test("the agenda lists the days with events", async ({ page }) => {
  await openBand(page);
  await page.getByRole("link", { name: "Agenda" }).click();
  await expect(page.getByRole("region", { name: "Monday 28 December" })).toContainText("Recording");
  await expect(page.getByRole("region", { name: "Tuesday 29 December" })).toContainText(
    "Rehearsal",
  );
});

test.describe("in New York", () => {
  test.use({ timezoneId: "America/New_York" });

  test("events move to the local time", async ({ page }) => {
    const { createToday } = await openBand(page);
    await createToday("Soundcheck");
    await page.getByRole("link", { name: "Week" }).click();
    await expect(page.getByRole("region", { name: "Saturday 26 December" })).toContainText("09:00");
  });
});

test("the back button leads to the page before", async ({ page }) => {
  await openBand(page);
  await page.goto("/settings");
  await page.getByRole("main").getByRole("link", { name: "Band" }).click();
  const title = page.getByRole("heading", { level: 1 });
  await expect(title).toHaveText("Band");
  await page.getByRole("button", { name: "Back" }).click();
  await expect(title).toHaveText("Settings");
});

test("without a page before, the back button leads to the calendar", async ({ page, context }) => {
  await openBand(page);
  const opened = await context.newPage();
  await opened.goto("/settings");
  await opened.getByRole("button", { name: "Back" }).click();
  await expect(opened).toHaveURL("/");
});
