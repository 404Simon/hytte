import type { Page } from "@playwright/test";

import { openBand } from "./band";
import { expect, test } from "./test";

interface Point {
  x: number;
  y: number;
}

function touchesAt({ x, y }: Point) {
  return [{ identifier: 0, clientX: x, clientY: y }];
}

async function swipe(page: Page, from: Point, to: Point) {
  const main = page.getByRole("main");
  await main.dispatchEvent("touchstart", { touches: touchesAt(from) });
  await main.dispatchEvent("touchmove", { touches: touchesAt(to) });
}

test("a finger swipes through months and weeks", async ({ page }) => {
  await openBand(page);
  await page.getByRole("link", { name: "Month" }).click();
  const title = page.getByRole("heading", { level: 1 });
  await expect(title).toContainText("December");
  await swipe(page, { x: 300, y: 400 }, { x: 100, y: 420 });
  await expect(title).toContainText("January");
  await swipe(page, { x: 100, y: 400 }, { x: 300, y: 420 });
  await expect(title).toContainText("December");
  await swipe(page, { x: 300, y: 600 }, { x: 200, y: 200 });
  await expect(title).toContainText("December");

  await page.getByRole("link", { name: "Week" }).click();
  const saturday = page.getByRole("region", { name: "Saturday 26 December" });
  await expect(saturday).toBeVisible();
  await swipe(page, { x: 300, y: 400 }, { x: 100, y: 420 });
  await expect(saturday).toBeHidden();
  await swipe(page, { x: 100, y: 400 }, { x: 300, y: 420 });
  await expect(saturday).toBeVisible();
});
