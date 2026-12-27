import { openBand, overflowOf, timed } from "./band";
import { expect, test } from "./test";

test("the month shows repeated and long events", async ({ page }) => {
  await openBand(page);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("December 2026");
  await expect(page.getByText("Rehearsal", { exact: true })).toHaveCount(5);
  await expect(page.getByText("Recording")).toHaveCount(1);
});

test("a full day lists all its events in a dialog", async ({ page }) => {
  await openBand(page);
  await page.setViewportSize({ width: 1280, height: 690 });
  const more = page.getByRole("button", { name: "1 more" });
  await expect(more).toHaveCount(1);
  await more.click();
  const day = page.getByRole("dialog", { name: "Tuesday 29 December" });
  await expect(day).toContainText("Studio 4");
  await expect(day).toContainText("Recording");
  await page.keyboard.press("Escape");
  await expect(day).toBeHidden();
});

test("moving through the months", async ({ page }) => {
  await openBand(page);
  const month = page.getByRole("heading", { level: 1 });
  await page.getByRole("button", { name: "Forward" }).click();
  await expect(month).toHaveText("January 2027");
  await page.reload();
  await expect(month).toHaveText("January 2027");
  await page.getByRole("button", { name: "Back" }).click();
  await expect(month).toHaveText("December 2026");
  await page.getByRole("button", { name: "Back" }).click();
  await expect(month).toHaveText("November 2026");
  await page.getByRole("button", { name: "Today", exact: true }).click();
  await expect(month).toHaveText("December 2026");
});

test("a hidden calendar stays hidden", async ({ page }) => {
  await openBand(page);
  const calendar = page.getByRole("checkbox", { name: "Rehearsals" });
  await page.getByText("Rehearsals").click();
  await expect(calendar).not.toBeChecked();
  await expect(page.getByText("Recording")).toBeHidden();
  await page.reload();
  await expect(calendar).not.toBeChecked();
  await expect(page.getByText("Recording")).toBeHidden();
  await page.getByText("Rehearsals").click();
  await expect(page.getByText("Recording")).toBeVisible();
});

test("the area of a day ends where the next one starts", async ({ page }) => {
  await openBand(page);
  const areaOf = (name: string) =>
    page.getByRole("main").getByRole("button", { name }).boundingBox();
  const tuesday = await areaOf("Tuesday 1 December");
  const wednesday = await areaOf("Wednesday 2 December");
  expect(tuesday?.width).toBeCloseTo(wednesday?.width ?? 0);
});

test("long titles and links fit into the dialog of a day", async ({ page }) => {
  const { createToday, createEvent } = await openBand(page);
  await createEvent({
    title: "Introduction to bioinformatics for translational medicine",
    location: `https://example.org/${"meeting".repeat(20)}`,
    schedule: { span: timed("2026-12-26", "09:00", "10:00") },
  });
  await createToday("Donaudampfschifffahrtsgesellschaftskapitänsversammlung");
  await createToday("Dinner");
  await createToday("Concert");
  await page.setViewportSize({ width: 1280, height: 690 });
  await page.getByRole("button", { name: "3 more" }).click();
  const dialog = page.getByRole("dialog", { name: "Saturday 26 December" });
  await expect(dialog.getByRole("link")).toHaveCount(4);
  expect(await overflowOf(dialog)).toBe(0);
});
