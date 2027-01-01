import { openBand } from "./band";
import { expect, test } from "./test";

test("the keyboard moves between views and weeks", async ({ page }) => {
  await openBand(page);
  const title = page.getByRole("heading", { level: 1 });
  await page.keyboard.press("w");
  await expect(title).toHaveText("Week 52 December");
  await expect(page.getByRole("region", { name: "Tuesday 22 December" })).toContainText(
    "Rehearsal19:00 – 21:30Studio 4",
  );
  await page.keyboard.press("ArrowRight");
  await expect(title).toHaveText("Week 53 January");
  await expect(page.getByRole("main").getByText("Recording")).toBeVisible();
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await expect(title).toHaveText("Week 51 December");
  await page.keyboard.press("t");
  await expect(title).toHaveText("Week 52 December");
  await page.keyboard.press("a");
  await expect(page.getByRole("link", { name: "Agenda" })).toHaveAttribute("aria-current", "page");
  await page.keyboard.press("m");
  await expect(title).toHaveText("December 2037");
});

test("the logo leads back to the start page", async ({ page }) => {
  await openBand(page);
  await page.goto("/?view=week&day=2038-03-01");
  await page.getByRole("link", { name: "Settings" }).click();
  await page.getByRole("link", { name: "hytte" }).click();
  await expect(page).toHaveURL("/");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("December 2037");
});

test("the small month marks the selected day and the week on screen", async ({ page }) => {
  await openBand(page);
  const marked = page
    .getByRole("complementary", { name: "Projects and calendars" })
    .getByRole("button", { name: "December", pressed: true });
  await expect(marked).toHaveText(["26"]);
  await page
    .getByRole("complementary", { name: "Projects and calendars" })
    .getByRole("button", { name: "Tuesday 8 December" })
    .click();
  await expect(marked).toHaveText(["8"]);
  await page.keyboard.press("t");
  await page.keyboard.press("w");
  await expect(marked).toHaveText(["21", "22", "23", "24", "25", "26", "27"]);
  await page.keyboard.press("ArrowLeft");
  await expect(marked).toHaveText(["14", "15", "16", "17", "18", "19", "20"]);
});

test("two fingers on a trackpad move one step per swipe", async ({ page }) => {
  await openBand(page);
  const title = page.getByRole("heading", { level: 1 });
  const wheel = (steps: number[]) =>
    page.getByRole("main").evaluate((main, deltas) => {
      for (const deltaX of deltas) {
        main.dispatchEvent(new WheelEvent("wheel", { deltaX, deltaY: 1, bubbles: true }));
      }
    }, steps);
  const swipeWithMomentum = [4, 15, 30, 42, 38, 30, 20, 12, 7, 4, 3, 2];
  await wheel(swipeWithMomentum);
  await expect(title).toHaveText("January 2038");
  await wheel(swipeWithMomentum);
  await expect(title).toHaveText("February 2038");
  await wheel(swipeWithMomentum.map((step) => -step));
  await expect(title).toHaveText("January 2038");
});

test("the days of a week stand exactly below their headings", async ({ page }) => {
  await openBand(page);
  await page.keyboard.press("w");
  const heading = await page.getByRole("heading", { name: "Sunday 27 December" }).boundingBox();
  const column = await page.getByRole("region", { name: "Sunday 27 December" }).boundingBox();
  const center = (box: typeof column) => (box === null ? 0 : box.x + box.width / 2);
  expect(center(column)).toBeCloseTo(center(heading), 0);
});
