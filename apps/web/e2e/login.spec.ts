import { setTimeout } from "node:timers/promises";

import { expect, test } from "./test";

import { openSettings } from "./pages";
import { ADMIN, logIn } from "./people";

test("logging in and out", async ({ page }) => {
  await page.goto("/");
  await expect(page).toHaveURL("/login");
  await logIn(page, ADMIN);
  await expect(page.getByRole("link", { name: "Agenda" })).toBeVisible();

  await page.reload();
  await openSettings(page);
  await page.getByRole("button", { name: "Log out" }).click();
  await expect(page).toHaveURL("/login");
});

test("the page stays in place when the fonts arrive late", async ({ page }) => {
  await page.route(/\.woff2$/, async (route) => {
    await setTimeout(500);
    await route.continue();
  });
  await page.goto("/login");
  const button = page.getByRole("button", { name: "Log in" });
  const link = page.getByRole("link", { name: "Forgot your password?" });
  await expect(button).toBeVisible();
  const boxes = () => Promise.all([button.boundingBox(), link.boundingBox()]);
  const before = await boxes();
  await page.evaluate(() => document.fonts.ready);
  expect(await boxes()).toEqual(before);
});

test("the page appears when the fonts fail to load", async ({ page }) => {
  await page.route(/\.woff2$/, (route) => route.abort());
  await page.goto("/login");
  await expect(page.getByRole("button", { name: "Log in" })).toBeVisible();
});

test("a wrong password is explained", async ({ page }) => {
  await page.goto("/login");
  await logIn(page, { ...ADMIN, password: "battery staple" });
  await expect(page.getByRole("alert")).toHaveText("The email or password is wrong.");
});

test("a password is shown on request", async ({ page }) => {
  await page.goto("/login");
  const password = page.getByLabel("Password");
  const reveal = page.getByRole("button", { name: "Show input" });
  await password.fill("battery staple");
  await expect(password).toHaveAttribute("type", "password");
  await reveal.click();
  await expect(password).toHaveAttribute("type", "text");
  await expect(password).toHaveValue("battery staple");
  await reveal.click();
  await expect(password).toHaveAttribute("type", "password");
});

test("too many wrong passwords block for a minute", async ({ page }) => {
  await page.goto("/login");
  const alert = page.getByRole("alert");
  for (const password of ["one", "two", "three", "four", "five"]) {
    await logIn(page, { ...ADMIN, password });
    await expect(alert).toHaveText("The email or password is wrong.");
    await page.getByLabel("Password").clear();
  }
  await logIn(page, ADMIN);
  await expect(alert).toHaveText("Too many attempts. Try again in 1 min.");
});

test.describe("in a German browser", () => {
  test.use({ locale: "de-AT" });

  test("the login page is German", async ({ page }) => {
    await page.goto("/login");
    await expect(page.getByRole("heading", { name: "Komm rein" })).toBeVisible();
  });
});
