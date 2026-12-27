import { openAgenda } from "./band";
import { expect, test } from "./test";

test.use({ channel: "chromium" });

test("a push message becomes a notification", async ({ page, context, baseURL }) => {
  await context.grantPermissions(["notifications"]);
  await openAgenda(page);
  await page.evaluate(() => navigator.serviceWorker.ready);
  const devtools = await context.newCDPSession(page);
  const registered = Promise.withResolvers<string>();
  devtools.on("ServiceWorker.workerRegistrationUpdated", ({ registrations }) => {
    for (const { registrationId } of registrations) registered.resolve(registrationId);
  });
  await devtools.send("ServiceWorker.enable");
  await devtools.send("ServiceWorker.deliverPushMessage", {
    origin: new URL(baseURL ?? "").origin,
    registrationId: await registered.promise,
    data: JSON.stringify({
      id: "gig_2026-12-29",
      title: "Gig",
      location: "Club",
      start: "2026-12-29",
      allDay: true,
      language: "en",
    }),
  });
  const shown = () =>
    page.evaluate(async () => {
      const registration = await navigator.serviceWorker.ready;
      const notifications = await registration.getNotifications();
      return notifications.map(({ title, body, tag }) => ({ title, body, tag }));
    });
  await expect
    .poll(shown)
    .toEqual([{ title: "Gig", body: "Tuesday 29 December\nClub", tag: "gig_2026-12-29" }]);
});
