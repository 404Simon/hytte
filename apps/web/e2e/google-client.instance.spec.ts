import { openAdminPages } from "./pages";
import { ADMIN, apiOf } from "./people";
import { expect, test } from "./test";

test("the setup guide returns only to change the Google client", async ({ page, baseURL }) => {
  const admin = await apiOf(ADMIN);
  await admin.PUT("/admin/google", { body: { clientId: "old-client", clientSecret: "secret" } });
  await openAdminPages(page);
  const google = page.getByRole("region", { name: "Google" });
  await expect(google).toContainText("Set up with the client old-client");
  await expect(google.getByLabel("Client ID")).toBeHidden();

  await google.getByRole("button", { name: "Change" }).click();
  await google.getByText("How to create a client").click();
  await expect(google.getByLabel("Redirect address")).toHaveValue(`${baseURL}/connect-google`);
  await google.getByLabel("Client ID").fill("new-client");
  await google.getByLabel("Client secret").fill("secret");
  await google.getByRole("button", { name: "Save" }).click();
  await expect(google).toContainText("Set up with the client new-client");
  await expect(google.getByLabel("Client ID")).toBeHidden();
});
