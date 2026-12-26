import { required } from "../src/api/client";
import { ADMIN, apiOf, createPerson, logIn } from "./people";
import { expect, test } from "./test";

test("choosing a new password with a link", async ({ page }) => {
  const { id } = await createPerson("Joan");
  const admin = await apiOf(ADMIN);
  const { token } = await required(
    admin.POST("/users/{id}/password-reset", { params: { path: { id } } }),
  );

  await page.goto(`/reset-password#${token}`);
  await page.getByLabel("New password").fill("a different one");
  await page.getByRole("button", { name: "Save password" }).click();
  await expect(page).toHaveURL("/");
});

test("a used password link explains itself", async ({ page }) => {
  await page.goto("/reset-password#gone");
  await page.getByLabel("New password").fill("a different one");
  await page.getByRole("button", { name: "Save password" }).click();
  await expect(page.getByRole("alert")).toContainText("This link no longer works");
});

test("a server without email says so", async ({ page }) => {
  await page.goto("/login");
  await page.getByRole("link", { name: "Forgot your password?" }).click();
  await page.getByLabel("Email").fill(ADMIN.email);
  await page.getByRole("button", { name: "Send link" }).click();
  await expect(page.getByRole("alert")).toContainText("can't send email");
});

test("changing the password", async ({ page }) => {
  const person = await createPerson("Barbara");
  await page.goto("/login");
  await logIn(page, person);
  await page.getByRole("link", { name: "Settings" }).click();

  await page.getByLabel("Current password").fill("not my password");
  await page.getByLabel("New password").fill("a different one");
  await page.getByRole("button", { name: "Save password" }).click();
  await expect(page.getByRole("alert")).toHaveText("Your current password is wrong.");

  await page.getByLabel("Current password").fill(person.password);
  await page.getByRole("button", { name: "Save password" }).click();
  await expect(page.getByText("Your password is changed.")).toBeVisible();

  await page.getByRole("button", { name: "Log out" }).click();
  await logIn(page, { ...person, password: "a different one" });
  await expect(page).toHaveURL("/");
});

test("choosing language and appearance", async ({ page }) => {
  await page.goto("/login");
  await logIn(page, await createPerson("Barbara"));
  await page.getByRole("link", { name: "Settings" }).click();

  const background = () =>
    page.locator("body").evaluate((body) => getComputedStyle(body).backgroundColor);
  const light = await background();
  await page.emulateMedia({ colorScheme: "dark" });
  await expect.poll(background).not.toBe(light);
  await page.getByText("Light").click();
  await expect.poll(background).toBe(light);
  await page.emulateMedia({ colorScheme: "light" });
  await page.getByText("Dark").click();
  await expect.poll(background).not.toBe(light);
  await page.getByText("Deutsch").click();
  await expect(page.getByRole("heading", { name: "Einstellungen" })).toBeVisible();

  await page.reload();
  await expect(page.getByRole("radio", { name: "Dunkel" })).toBeChecked();
  await expect(page.locator("html")).toHaveAttribute("lang", "de");
});
