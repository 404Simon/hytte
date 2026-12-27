import { openAdminPages } from "./pages";
import { expect, test } from "./test";

test("the admin sets up Google", async ({ page, baseURL }) => {
  await openAdminPages(page);
  const google = page.getByRole("region", { name: "Google" });
  await google.getByText("How to create a client").click();
  await expect(google.getByLabel("Redirect address")).toHaveValue(`${baseURL}/connect-google`);
  await google.getByLabel("Client ID").fill("my-client");
  await google.getByLabel("Client secret").fill("secret");
  await google.getByRole("button", { name: "Save" }).click();
  await expect(google).toContainText("Set up with the client my-client");
});
