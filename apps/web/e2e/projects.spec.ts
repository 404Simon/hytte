import type { Page } from "@playwright/test";

import { required } from "../src/api/client";
import { openBand } from "./band";
import { createPerson, logIn, uniqueEmail } from "./people";
import { expect, test } from "./test";

async function openProject(page: Page) {
  const band = await openBand(page);
  await page.goto(`/projects/${band.project.id}`);
  const region = (name: string) => page.getByRole("region", { name });
  const members = region("Members");
  return {
    ...band,
    calendars: region("Calendars"),
    members,
    trash: region("Trash"),
    memberRow: (text: string) => members.getByRole("listitem").filter({ hasText: text }),
  };
}

async function invite(page: Page, email: string) {
  await page.getByRole("button", { name: "Invite", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Invite someone" });
  await dialog.getByLabel("Email").fill(email);
  await dialog.getByRole("button", { name: "Invite" }).click();
  return dialog;
}

test("a project is created and renamed", async ({ page }) => {
  await page.goto("/login");
  await logIn(page, await createPerson("Nina"));
  await page.getByRole("link", { name: "Settings" }).click();
  await page.getByRole("main").getByRole("button", { name: "New project" }).click();
  await page.getByRole("dialog").getByLabel("Name").fill("Band");
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Band" })).toBeVisible();

  await page.getByLabel("Name of the project").fill("Orchestra");
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Orchestra" })).toBeVisible();
});

test("a calendar is created, renamed, deleted and restored", async ({ page }) => {
  const { calendars, trash } = await openProject(page);
  await calendars.getByRole("button", { name: "New calendar" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Name").fill("Concerts");
  await dialog.getByRole("button", { name: "Save" }).click();
  await calendars.getByRole("button", { name: "Concerts" }).click();
  await expect(dialog.getByLabel("Name")).toHaveValue("Concerts");
  await dialog.getByLabel("Name").fill("Shows");
  await dialog.getByRole("button", { name: "Save" }).click();

  const shows = calendars.getByRole("button", { name: "Shows" });
  await shows.click();
  await page.getByRole("button", { name: "Delete calendar" }).click();
  await expect(shows).toBeHidden();
  await trash.getByRole("button", { name: "Restore" }).click();
  await expect(shows).toBeVisible();
  await expect(trash).toContainText("The trash is empty.");
});

test("deleted events come back from the trash", async ({ page }) => {
  const { api, rehearsal, trash } = await openProject(page);
  await expect(trash).toContainText("The trash is empty.");
  await api.DELETE("/events/{id}", { params: { path: { id: rehearsal } } });
  const item = trash.getByRole("listitem").filter({ hasText: "Rehearsal" });
  await expect(item).toContainText("1 December 2026");
  await item.getByRole("button", { name: "Restore" }).click();
  await expect(trash).toContainText("The trash is empty.");
  await page.goto("/?view=agenda");
  await expect(page.getByRole("region", { name: "Tuesday 29 December" })).toContainText(
    "Rehearsal",
  );
});

test("a member is invited, changes role and is removed", async ({ page }) => {
  const { addMember, memberRow } = await openProject(page);
  await addMember("Oskar", "editor");
  const oskar = memberRow("Oskar");
  const role = oskar.getByRole("combobox");
  await expect(role).toHaveValue("editor");
  await role.selectOption("Can view");
  await expect(role).toHaveValue("viewer");
  await page.reload();
  await expect(role).toHaveValue("viewer");

  await oskar.getByRole("button", { name: "Remove" }).click();
  const confirmation = page.getByRole("dialog", { name: "Remove Oskar?" });
  await confirmation.getByRole("button", { name: "Remove" }).click();
  await expect(oskar).toBeHidden();
});

test("an invite is sent and taken back", async ({ page }) => {
  const { memberRow } = await openProject(page);
  const { email } = await createPerson("Oskar");
  const dialog = await invite(page, email);
  await expect(dialog).toContainText("sees the invite in Hytte");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(memberRow(email)).toContainText("Invited");

  await invite(page, email);
  await expect(dialog).toContainText("already a member or invited");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await memberRow(email).getByRole("button", { name: "Take back" }).click();
  await expect(memberRow(email)).toBeHidden();
});

test("a person without an account is invited with a link", async ({ page }) => {
  await openProject(page);
  const email = uniqueEmail("Stranger");
  const dialog = await invite(page, email);
  await expect(dialog).toContainText(`${email} has no account yet`);
  await expect(dialog.getByLabel("Link")).toHaveValue(/\/invite#.+/);
});

test("viewers see a project but cannot change it", async ({ page }) => {
  const { addMember, project, calendars, members, trash } = await openProject(page);
  const oskar = await addMember("Oskar", "viewer");
  await page.context().clearCookies();
  await page.goto("/login");
  await logIn(page, oskar);
  await expect(page.getByRole("heading", { level: 1, name: "December" })).toBeVisible();
  await page.goto(`/projects/${project.id}`);
  await expect(calendars.getByRole("button", { name: "Rehearsals" })).toBeDisabled();
  await expect(calendars.getByRole("button", { name: "New calendar" })).toBeHidden();
  await expect(members.getByRole("listitem")).toHaveCount(2);
  await expect(members.getByRole("combobox")).toBeHidden();
  await expect(members.getByRole("button", { name: "Invite" })).toBeHidden();
  await expect(page.getByRole("button", { name: "Delete project" })).toBeHidden();
  await expect(trash).toBeHidden();

  await members.getByRole("button", { name: "Leave project" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Leave project" }).click();
  await expect(page).not.toHaveURL(/projects/);
  expect(await required(oskar.api.GET("/projects"))).toHaveLength(1);
});

test("the last owner cannot leave but can delete the project", async ({ page }) => {
  const { api } = await openProject(page);
  await page.getByRole("button", { name: "Leave project" }).click();
  const leaving = page.getByRole("dialog", { name: "Leave Band?" });
  await leaving.getByRole("button", { name: "Leave project" }).click();
  await expect(leaving).toContainText("A project needs an owner");
  await leaving.getByRole("button", { name: "Cancel" }).click();

  await page.getByRole("button", { name: "Delete project" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Delete project" }).click();
  await expect(page).not.toHaveURL(/projects/);
  expect(await required(api.GET("/projects"))).toHaveLength(1);
});
