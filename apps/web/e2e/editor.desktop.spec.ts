import { eventOn, openBand } from "./band";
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

test("the calendar stays usable beside an open event", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  await openBand(page);
  const main = page.getByRole("main");
  await main.getByRole("link", { name: "Recording" }).click();
  await expect(page.getByRole("dialog", { name: "Recording" })).toBeVisible();
  await main.getByRole("button", { name: "Tuesday 1 December" }).click();
  const day = page.getByRole("dialog", { name: "Tuesday 1 December" });
  await day.getByRole("link", { name: "Rehearsal" }).click();
  await expect(day).toBeHidden();
  await expect(page.getByRole("dialog", { name: "Rehearsal" })).toBeVisible();

  await main.getByRole("button", { name: "Wednesday 2 December" }).click();
  await expect(page.getByRole("dialog", { name: "New event" })).toBeVisible();
});

test("a double click beside an open event changes the clicked one", async ({ page }) => {
  await openBand(page);
  await page.keyboard.press("w");
  await eventOn(page, "Tuesday 22 December", "Rehearsal").dblclick();
  const editor = page.getByRole("dialog", { name: "Edit event" });
  await expect(editor.getByLabel("Title")).toHaveValue("Rehearsal");
});

test("a click into the week creates an event at that time", async ({ page }) => {
  await openBand(page);
  await page.keyboard.press("w");
  const wednesday = page.getByRole("region", { name: "Wednesday 23 December" });
  await wednesday.getByRole("button").click({ position: { x: 40, y: 14.6 * 56 } });
  const editor = page.getByRole("dialog", { name: "New event" });
  await editor.getByLabel("Title").fill("Brunch");
  await editor.getByRole("button", { name: "Add event" }).click();
  await expect(wednesday.getByRole("link", { name: "Brunch" })).toContainText("14:30 – 15:30");
});
