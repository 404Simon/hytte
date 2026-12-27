import { openBand } from "./band";
import { expect, test } from "./test";

test("the page stays in place behind a dialog", async ({ page }) => {
  const { project } = await openBand(page);
  await page.goto(`/projects/${project.id}`);
  const title = page.getByText("Band", { exact: true }).last();
  await expect(title).toBeVisible();
  const before = await title.boundingBox();
  await page.getByRole("main").getByRole("button", { name: "Rehearsals" }).click();
  await page.getByRole("dialog").getByLabel("Name").click();
  expect(await title.boundingBox()).toEqual(before);
});
