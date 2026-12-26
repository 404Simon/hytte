import { expect, test } from "./test";

import { ADMIN } from "./admin";

test("logging in and out", async ({ page }) => {
  await page.goto("/");
  await expect(page).toHaveURL("/login");
  await page.getByLabel("Email").fill(ADMIN.email);
  await page.getByLabel("Password").fill(ADMIN.password);
  await page.getByRole("button", { name: "Log in" }).click();
  await expect(page).toHaveURL("/");

  await page.reload();
  await page.getByRole("button", { name: "Log out" }).click();
  await expect(page).toHaveURL("/login");
});

test("a wrong password is explained", async ({ page }) => {
  await page.goto("/login");
  await page.getByLabel("Email").fill(ADMIN.email);
  await page.getByLabel("Password").fill("battery staple");
  await page.getByRole("button", { name: "Log in" }).click();
  await expect(page.getByRole("alert")).toHaveText("The email or password is wrong.");
});

test.describe("in a German browser", () => {
  test.use({ locale: "de-AT" });

  test("the login page is German", async ({ page }) => {
    await page.goto("/login");
    await expect(page.getByRole("heading", { name: "Komm rein" })).toBeVisible();
  });
});
