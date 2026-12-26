import type { Page } from "@playwright/test";

import { required } from "../src/api/client";
import { deleteProject, openAdminPages } from "./pages";
import { apiOf, createPerson, logIn, newClient, uniqueEmail } from "./people";
import { expect, test } from "./test";

async function visit(page: Page) {
  const link = await page.getByLabel("Link", { exact: true }).inputValue();
  const context = await page.context().browser()?.newContext({ extraHTTPHeaders: newClient() });
  if (context === undefined) throw new Error("The browser is closed");
  const visitor = await context.newPage();
  await visitor.goto(link);
  return visitor;
}

test("the admin invites a person with a link", async ({ page }) => {
  await openAdminPages(page);
  await page.getByRole("button", { name: "Invite" }).click();
  await page.getByRole("button", { name: "Create invite" }).click();
  const visitor = await visit(page);
  const email = uniqueEmail("Grace");
  await visitor.getByLabel("Name").fill("Grace");
  await visitor.getByLabel("Email").fill(email);
  await visitor.getByLabel("Password").fill("battery staple");
  await visitor.getByRole("button", { name: "Create account" }).click();
  await expect(visitor.getByRole("button", { name: "Today" })).toBeVisible();

  await page.reload();
  await expect(page.getByRole("region", { name: "People" })).toContainText(email);
});

test("the admin takes back an invite sent by an owner", async ({ page }) => {
  const nina = await apiOf(await createPerson("Nina"));
  const { id } = await required(nina.POST("/projects", { body: { name: "Band" } }));
  const email = uniqueEmail("Stranger");
  const params = { path: { id } };
  await nina.POST("/projects/{id}/invites", { params, body: { email, role: "viewer" } });
  await openAdminPages(page);
  const row = page
    .getByRole("region", { name: "Open invites" })
    .getByRole("listitem")
    .filter({ hasText: email });
  await row.getByRole("button", { name: "Take back" }).click();
  await expect(row).toBeHidden();
  expect(await required(nina.GET("/projects/{id}/invites", { params }))).toEqual([]);
});

test("the admin helps with a password and removes a person", async ({ page }) => {
  const { email } = await createPerson("Konrad");
  await openAdminPages(page);
  const person = page.getByRole("listitem").filter({ hasText: email });
  await person.getByRole("button", { name: "New password" }).click();
  const visitor = await visit(page);
  await visitor.getByLabel("New password").fill("another horse");
  await visitor.getByRole("button", { name: "Save password" }).click();
  await expect(visitor.getByRole("button", { name: "Today" })).toBeVisible();

  await page.keyboard.press("Escape");
  await person.getByRole("button", { name: "Remove" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Remove" }).click();
  await expect(person).toBeHidden();
});

test("the admin makes another person an admin", async ({ page }) => {
  const { email } = await createPerson("Lea");
  await openAdminPages(page);
  const role = page.getByRole("listitem").filter({ hasText: email }).getByRole("combobox");
  await expect(role).toHaveValue("member");
  await role.selectOption("admin");
  await expect(role).toHaveValue("admin");
  await role.selectOption("member");
  await expect(role).toHaveValue("member");
});

test("the admin renames and deletes a project of others", async ({ page }) => {
  const nina = await apiOf(await createPerson("Nina"));
  const name = `Garden ${crypto.randomUUID()}`;
  await nina.POST("/projects", { body: { name } });
  await openAdminPages(page);
  await page.getByRole("link", { name }).click();
  await expect(page.getByRole("region", { name: "Members" })).toContainText("Nina");
  await page.getByLabel("Name of the project").fill(`${name} Club`);
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("heading", { level: 1, name: `${name} Club` })).toBeVisible();

  await deleteProject(page);
  await expect(page).toHaveURL("/admin");
  await expect(page.getByRole("link", { name })).toBeHidden();
  expect(await required(nina.GET("/projects"))).toHaveLength(1);
});

test("other people do not get the admin pages", async ({ page }) => {
  await page.goto("/login");
  await logIn(page, await createPerson("Oskar"));
  await page.getByRole("link", { name: "Settings" }).click();
  await expect(page.getByRole("heading", { name: "Projects" })).toBeVisible();
  await expect(page.getByRole("link", { name: "People and projects" })).toBeHidden();
  await page.goto("/admin");
  await expect(page).toHaveURL("/");
});
