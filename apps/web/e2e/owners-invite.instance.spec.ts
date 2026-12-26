import { openBand } from "./band";
import { invite, openAdminPages } from "./pages";
import { newClient, uniqueEmail } from "./people";
import { expect, test } from "./test";

test("the admin decides if owners may invite new people", async ({ page, browser }) => {
  const admin = await browser.newPage({ extraHTTPHeaders: newClient() });
  await openAdminPages(admin);
  const allowed = admin.getByRole("checkbox", { name: "Project owners may invite" });
  await expect(allowed).toBeChecked();
  await allowed.press("Space");
  await expect(allowed).not.toBeChecked();

  const { project } = await openBand(page);
  await page.goto(`/projects/${project.id}`);
  const dialog = await invite(page, uniqueEmail("Stranger"));
  await expect(dialog).toContainText("Only the admin can invite people");

  await allowed.press("Space");
  await expect(allowed).toBeChecked();
  await dialog.getByRole("button", { name: "Invite" }).click();
  await expect(dialog).toContainText("has no account yet");
});
