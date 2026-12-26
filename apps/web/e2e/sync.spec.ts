import { required } from "../src/api/client";
import { apiOf, createPerson, logIn } from "./people";
import { expect, test } from "./test";

test.use({ viewport: { width: 1440, height: 1000 } });

test("changes appear live and stay without a connection", async ({ page, context }) => {
  const person = await createPerson("Hedy");
  const hedy = await apiOf(person);
  await page.goto("/login");
  await logIn(page, person);

  const { id } = await required(hedy.POST("/projects", { body: { name: "Orchestra" } }));
  const createCalendar = (name: string) =>
    hedy.POST("/projects/{id}/calendars", {
      params: { path: { id } },
      body: { name, color: "#e8a33d" },
    });
  const project = page.getByRole("region", { name: "Orchestra" });
  await expect(project).toBeVisible();
  await createCalendar("Concerts");
  await expect(project.getByText("Concerts")).toBeVisible();

  await page.evaluate(() => navigator.serviceWorker.ready);
  await context.setOffline(true);
  await page.reload();
  await expect(project.getByText("Concerts")).toBeVisible();
  await expect(page.getByText("Offline.")).toBeVisible();

  await createCalendar("Rehearsals");
  await context.setOffline(false);
  await expect(project.getByText("Rehearsals")).toBeVisible({ timeout: 10_000 });
  await expect(page.getByText("Offline.")).toBeHidden();
});

test("another person on the same browser starts empty", async ({ page }) => {
  const first = await createPerson("Emmy");
  const second = await createPerson("Sofia");
  await (await apiOf(first)).POST("/projects", { body: { name: "Secret plans" } });

  await page.goto("/login");
  await logIn(page, first);
  await expect(page.getByRole("region", { name: "Secret plans" })).toBeVisible();
  await page.getByRole("link", { name: "Settings" }).click();
  await page.getByRole("button", { name: "Log out" }).click();
  await logIn(page, second);
  await expect(page.getByRole("region", { name: "Personal" })).toBeVisible();
  await expect(page.getByRole("region", { name: "Secret plans" })).toBeHidden();
});
