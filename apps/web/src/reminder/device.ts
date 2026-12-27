import { create } from "zustand";

import { api, ApiError, OfflineError, required } from "../api/client";
import { ownZone } from "../time/moments";

type State = "unsupported" | "blocked" | "off" | "noService" | "on";

const PUSH_SERVICE_TIMEOUT = 10_000;

export const useDevice = create<{ state: State }>(() => ({ state: stateFromPermission() }));

function stateFromPermission(): State {
  if (!("PushManager" in window && "Notification" in window)) return "unsupported";
  return Notification.permission === "denied" ? "blocked" : "off";
}

export async function turnOn() {
  await Notification.requestPermission();
  if (Notification.permission !== "granted") {
    useDevice.setState({ state: stateFromPermission() });
    return;
  }
  try {
    await register();
  } catch (error) {
    if (!(error instanceof DOMException && error.name === "AbortError")) throw error;
    useDevice.setState({ state: "noService" });
  }
}

export async function turnOff() {
  await api.DELETE("/push/device");
  const subscription = await (await pushManager()).getSubscription();
  await subscription?.unsubscribe();
  useDevice.setState({ state: "off" });
}

export async function renewDevice() {
  if (stateFromPermission() !== "off" || Notification.permission !== "granted") return;
  if ((await (await pushManager()).getSubscription()) === null) return;
  useDevice.setState({ state: "on" });
  try {
    await register();
  } catch (error) {
    if (!(error instanceof OfflineError || error instanceof ApiError)) throw error;
  }
}

async function pushManager(): Promise<PushManager> {
  const { pushManager: manager } = await navigator.serviceWorker.ready;
  return manager;
}

async function register() {
  const { key } = await required(api.GET("/push/key"));
  const manager = await pushManager();
  const subscription = await Promise.race([subscribe(manager, key), noAnswer()]);
  const { endpoint, keys } = subscription.toJSON();
  const { p256dh, auth } = keys ?? {};
  if (endpoint === undefined || p256dh === undefined || auth === undefined) {
    throw new Error("The browser sent an incomplete push subscription");
  }
  await api.PUT("/push/device", {
    body: { endpoint, keys: { p256dh, auth }, zone: ownZone() },
  });
  useDevice.setState({ state: "on" });
}

async function subscribe(manager: PushManager, applicationServerKey: string) {
  const options = { userVisibleOnly: true, applicationServerKey };
  try {
    return await manager.subscribe(options);
  } catch (error) {
    const outdated = await manager.getSubscription();
    if (outdated === null) throw error;
    await outdated.unsubscribe();
    return manager.subscribe(options);
  }
}

function noAnswer(): Promise<never> {
  return new Promise((_, reject) => {
    setTimeout(
      () => reject(new DOMException("The push service did not answer", "AbortError")),
      PUSH_SERVICE_TIMEOUT,
    );
  });
}
