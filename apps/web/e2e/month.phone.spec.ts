import { openBand } from "./band";
import { expect, test } from "./test";

test("a selected day lists its events and the days after it", async ({ page }) => {
  await openBand(page);
  await page.getByRole("link", { name: "Month" }).click();
  await expect(page.getByRole("region", { name: "Today" })).toContainText("Nothing planned");
  await expect(page.getByRole("region", { name: "Monday" })).toContainText("Recording");

  await page.getByRole("button", { name: "Tuesday 8 December" }).click();
  const tuesday = page.getByRole("region", { name: "Tuesday" }).first();
  await expect(tuesday).toContainText("Rehearsal");
  await expect(tuesday).toContainText("Studio 4");
  await expect(tuesday).toContainText("19:00");
});
