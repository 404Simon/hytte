import { openBand } from "./band";
import { openSettings } from "./pages";
import { createPerson, logIn } from "./people";
import { expect, test } from "./test";

test("changes appear live and stay without a connection", async ({ page, context }) => {
  const { createToday } = await openBand(page);
  const event = (name: string) => page.getByRole("link", { name }).first();
  await createToday("Soundcheck");
  await expect(event("Soundcheck")).toBeVisible();

  await page.evaluate(() => navigator.serviceWorker.ready);
  await context.setOffline(true);
  await page.reload();
  await expect(event("Soundcheck")).toBeVisible();
  await expect(page.getByText("Offline.")).toBeVisible();

  await createToday("Encore");
  await context.setOffline(false);
  await expect(event("Encore")).toBeVisible({ timeout: 10_000 });
  await expect(page.getByText("Offline.")).toBeHidden();
});

test("another person on the same browser starts empty", async ({ page }) => {
  const { createToday } = await openBand(page);
  await createToday("Secret plans");
  const secret = page.getByRole("link", { name: "Secret plans" });
  await expect(secret.first()).toBeVisible();
  await openSettings(page);
  await page.getByRole("button", { name: "Log out" }).click();
  await logIn(page, await createPerson("Sofia"));
  await expect(page.getByRole("heading", { level: 1, name: "December" })).toBeVisible();
  await expect(secret).toHaveCount(0);
});

test.describe("without a service worker", () => {
  test.use({ serviceWorkers: "block" });

  test("another person on the same browser waits for their own events", async ({ page }) => {
    await openBand(page);
    await openSettings(page);
    await page.getByRole("button", { name: "Log out" }).click();
    const loading = Promise.withResolvers<void>();
    const answer = Promise.withResolvers<void>();
    await page.route("**/changes?*", async (route) => {
      loading.resolve();
      await answer.promise;
      await route.continue();
    });
    await logIn(page, await createPerson("Sofia"));
    await loading.promise;
    await page.evaluate(() => new Promise(requestAnimationFrame));
    await expect(page.getByRole("heading", { level: 1, name: "December" })).toBeHidden();
    answer.resolve();
    await expect(page.getByRole("heading", { level: 1, name: "December" })).toBeVisible();
  });
});
