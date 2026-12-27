import { openBand } from "./band";
import { expect, test } from "./test";

test("the keyboard opens search and picks a result", async ({ page }) => {
  const { createToday } = await openBand(page);
  await createToday("Soundcheck");
  await createToday("Sound recording");
  const dialog = page.getByRole("dialog", { name: "Search" });
  await page.keyboard.press("/");
  await page.keyboard.type("sound");
  await expect(dialog.getByRole("link")).toHaveCount(2);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(dialog.getByRole("link").nth(1)).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("ArrowUp");
  await expect(dialog.getByRole("searchbox")).toBeFocused();
  await page.keyboard.type("check");
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(page.getByRole("dialog", { name: "Soundcheck" })).toBeVisible();

  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const button = page.getByRole("button", { name: "Search" });
  await button.press("Enter");
  await expect(dialog).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(button).toBeFocused();
  await page.keyboard.press("Control+k");
  await expect(dialog).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
});

test("search finds events in hidden calendars", async ({ page }) => {
  await openBand(page);
  const main = page.getByRole("main");
  await expect(main.getByText("Recording").first()).toBeVisible();
  await page.getByRole("complementary").getByText("Rehearsals").click();
  await expect(main.getByText("Recording")).toHaveCount(0);
  await page.keyboard.press("/");
  await page.keyboard.type("recording");
  await page.getByRole("dialog", { name: "Search" }).getByRole("link").click();
  await expect(page.getByRole("dialog", { name: "Recording" })).toBeVisible();
});
