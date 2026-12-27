declare const self: ServiceWorkerGlobalScope;
declare const VERSION: string;
declare const FILES: string[];

const CACHE = `hytte-${VERSION}`;
const PAGE = "/";

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll([PAGE, ...FILES])));
  void self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  event.waitUntil(deleteOldCaches().then(() => self.clients.claim()));
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  if (request.mode === "navigate") {
    event.respondWith(fetch(request).catch(() => cached(PAGE)));
  } else if (new URL(request.url).pathname.startsWith("/assets/")) {
    event.respondWith(cached(request));
  }
});

interface Reminder {
  id: string;
  title: string;
  location: string;
  start: string;
  allDay: boolean;
  language: string;
}

self.addEventListener("push", (event) => {
  const reminder: unknown = event.data?.json();
  if (!isReminder(reminder)) return;
  const { id, title, location } = reminder;
  const body = [startOf(reminder), location].filter((line) => line !== "").join("\n");
  event.waitUntil(
    self.registration.showNotification(title, { body, tag: id, icon: "/icon-192.png" }),
  );
});

self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  event.waitUntil(open(`/?event=${event.notification.tag}`));
});

function isReminder(value: unknown): value is Reminder {
  return typeof value === "object" && value !== null && "start" in value;
}

function startOf({ start, allDay, language }: Reminder): string {
  const locales = [
    ...navigator.languages.filter((tag) => tag.startsWith(`${language}-`)),
    language,
  ];
  const at = new Date(start);
  const time = { hour: "2-digit", minute: "2-digit" } as const;
  const day = { weekday: "long", day: "numeric", month: "long" } as const;
  if (allDay) return at.toLocaleDateString(locales, { ...day, timeZone: "UTC" });
  if (at.toDateString() === new Date().toDateString()) return at.toLocaleTimeString(locales, time);
  return at.toLocaleString(locales, { ...day, ...time });
}

async function open(url: string) {
  const [client] = await self.clients.matchAll({ type: "window" });
  if (client === undefined) return self.clients.openWindow(url);
  await client.focus();
  return client.navigate(url);
}

async function cached(request: Request | string): Promise<Response> {
  return (await caches.match(request)) ?? fetch(request);
}

async function deleteOldCaches() {
  const names = await caches.keys();
  await Promise.all(names.filter((name) => name !== CACHE).map((name) => caches.delete(name)));
}
