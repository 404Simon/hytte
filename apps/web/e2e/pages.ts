import type { Page } from "@playwright/test";

import { ADMIN, logIn } from "./people";

export async function openSettings(page: Page) {
  const link = page.getByRole("link", { name: "Settings" });
  const sidebarButton = page.getByRole("button", { name: "Projects and calendars" });
  await link.or(sidebarButton).filter({ visible: true }).first().waitFor();
  if (await link.isHidden()) await sidebarButton.click();
  await link.click();
}

export async function openAdminPages(page: Page) {
  await page.goto("/login");
  await logIn(page, ADMIN);
  await openSettings(page);
  await page.getByRole("link", { name: "People and projects" }).click();
}

export async function invite(page: Page, email: string) {
  await page.getByRole("button", { name: "Invite", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Invite someone" });
  await dialog.getByLabel("Email").fill(email);
  await dialog.getByRole("button", { name: "Invite" }).click();
  return dialog;
}

export async function deleteProject(page: Page) {
  await page.getByRole("button", { name: "Delete project" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Delete project" }).click();
}
