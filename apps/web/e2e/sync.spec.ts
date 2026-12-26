import { openBand, timed } from "./band";
import { createPerson, logIn } from "./people";
import { expect, test } from "./test";

test("changes appear live and stay without a connection", async ({ page, context }) => {
  const { createEvent } = await openBand(page);
  const createToday = (title: string) =>
    createEvent({ title, schedule: { span: timed("2026-12-26", "15:00", "16:00") } });
  const main = page.getByRole("main");
  await createToday("Soundcheck");
  await expect(main.getByText("Soundcheck")).toBeVisible();

  await page.evaluate(() => navigator.serviceWorker.ready);
  await context.setOffline(true);
  await page.reload();
  await expect(main.getByText("Soundcheck")).toBeVisible();
  await expect(page.getByText("Offline.")).toBeVisible();

  await createToday("Encore");
  await context.setOffline(false);
  await expect(main.getByText("Encore")).toBeVisible({ timeout: 10_000 });
  await expect(page.getByText("Offline.")).toBeHidden();
});

test("another person on the same browser starts empty", async ({ page }) => {
  const { createEvent } = await openBand(page);
  await createEvent({
    title: "Secret plans",
    schedule: { span: timed("2026-12-26", "15:00", "16:00") },
  });
  await expect(page.getByText("Secret plans")).toBeVisible();
  await page.getByRole("link", { name: "Settings" }).click();
  await page.getByRole("button", { name: "Log out" }).click();
  await logIn(page, await createPerson("Sofia"));
  await expect(page.getByRole("heading", { level: 1, name: "December" })).toBeVisible();
  await expect(page.getByText("Secret plans")).toBeHidden();
});
