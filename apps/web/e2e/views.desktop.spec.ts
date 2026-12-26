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
  await expect(page.getByText("Recording")).toBeVisible();
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await expect(title).toHaveText("Week 51 December");
  await page.keyboard.press("t");
  await expect(title).toHaveText("Week 52 December");
  await page.keyboard.press("a");
  await expect(page.getByRole("link", { name: "Agenda" })).toHaveAttribute("aria-current", "page");
  await page.keyboard.press("m");
  await expect(title).toHaveText("December 2026");
});
