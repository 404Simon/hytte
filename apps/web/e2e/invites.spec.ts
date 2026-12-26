import { required } from "../src/api/client";
import { ADMIN, apiOf, createPerson, inviteToProject, logIn, uniqueEmail } from "./people";
import { expect, test } from "./test";

test("joining Hytte with an invite link", async ({ page }) => {
  const admin = await apiOf(ADMIN);
  const { token } = await required(admin.POST("/invites", { body: {} }));

  await page.goto(`/invite#${token}`);
  await page.getByLabel("Name").fill("Grace");
  await page.getByLabel("Email").fill(ADMIN.email);
  await page.getByLabel("Password").fill("battery staple");
  await page.getByRole("button", { name: "Create account" }).click();
  await expect(page.getByRole("alert")).toContainText("already has an account");

  await page.getByLabel("Email").fill(uniqueEmail("Grace"));
  await page.getByRole("button", { name: "Create account" }).click();
  await expect(page).toHaveURL("/");
});

test("a new person registers and accepts a project invite", async ({ page }) => {
  const email = uniqueEmail("Linus");
  const { token } = await inviteToProject("Band", email);

  await page.goto(`/invite#${token}`);
  await expect(page.getByRole("heading")).toHaveText(/invited you to join Band$/);
  await page.getByRole("button", { name: "Create account" }).click();
  await expect(page.getByLabel("Email")).toHaveValue(email);
  await page.getByLabel("Name").fill("Linus");
  await page.getByLabel("Password").fill("battery staple");
  await page.getByRole("button", { name: "Create account" }).click();

  await page.getByRole("dialog").getByRole("button", { name: "Accept" }).click();
  await expect(page.getByRole("dialog")).toBeHidden();
  await page.reload();
  await expect(page.getByRole("heading").first()).toBeVisible();
  await expect(page.getByRole("dialog")).toBeHidden();
});

test("a person with another email logs in and declines", async ({ page }) => {
  const person = await createPerson("Margaret");
  const { token } = await inviteToProject("Choir", uniqueEmail("Margaret"));

  await page.goto(`/invite#${token}`);
  await page.getByRole("button", { name: "Log in" }).click();
  await logIn(page, person);

  await expect(page.getByRole("dialog")).toContainText("invited you to join Choir");
  await page.getByRole("button", { name: "Decline" }).click();
  await expect(page.getByRole("dialog")).toBeHidden();
});

test("a used invite link explains itself", async ({ page }) => {
  await page.goto("/invite#gone");
  await expect(page.getByRole("heading")).toHaveText("This invite no longer works");
});
