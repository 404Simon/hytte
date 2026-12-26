import { openBand } from "./band";
import { expect, test } from "./test";

test("a key opens the editor and the title is ready to type", async ({ page }) => {
  await openBand(page);
  await page.keyboard.press("n");
  const editor = page.getByRole("dialog", { name: "New event" });
  await expect(editor.getByLabel("Title")).toBeFocused();
  await page.keyboard.type("Brunch tomorrow 10:30");
  await page.keyboard.press("Enter");
  await expect(editor).toBeHidden();
  await expect(page.getByRole("main").getByRole("link", { name: "Brunch" })).toBeVisible();
});
