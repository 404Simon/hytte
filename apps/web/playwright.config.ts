import { defineConfig, devices } from "@playwright/test";

import { ADMIN } from "./e2e/people";

const PORT = "4810";
const HTTPS_PORT = "4812";
const GOOGLE_PORT = "4813";
const DATA_DIR = "../../target/e2e";
const COMPACT = "*.compact.spec.ts";
const DESKTOP = "*.desktop.spec.ts";
const PHONE = "*.phone.spec.ts";
const INSTANCE = "*.instance.spec.ts";
const DESKTOP_SIZE = { width: 1440, height: 1000 };
const CI = process.env["CI"] !== undefined;

export default defineConfig({
  testDir: "e2e",
  fullyParallel: true,
  forbidOnly: CI,
  use: {
    baseURL: `http://localhost:${PORT}`,
    locale: "en-GB",
    timezoneId: "Europe/Berlin",
    trace: "retain-on-failure",
    actionTimeout: 5000,
  },
  projects: [
    {
      name: "desktop",
      testIgnore: [COMPACT, PHONE, INSTANCE],
      use: {
        viewport: DESKTOP_SIZE,
        launchOptions: { ignoreDefaultArgs: ["--hide-scrollbars"] },
      },
    },
    {
      name: "fold",
      testIgnore: [DESKTOP, PHONE, INSTANCE],
      use: { viewport: { width: 852, height: 883 }, hasTouch: true },
    },
    {
      name: "phone",
      testIgnore: [DESKTOP, INSTANCE],
      use: { viewport: { width: 412, height: 915 }, hasTouch: true },
    },
    {
      name: "instance",
      testMatch: INSTANCE,
      dependencies: ["desktop", "fold", "phone"],
      use: { viewport: DESKTOP_SIZE },
    },
    {
      name: "webkit",
      testIgnore: [COMPACT, PHONE, INSTANCE],
      use: {
        ...devices["Desktop Safari"],
        baseURL: `https://localhost:${HTTPS_PORT}`,
        ignoreHTTPSErrors: true,
      },
    },
  ],
  webServer: [
    {
      command: `rm -rf ${DATA_DIR} && mkdir -p ${DATA_DIR} && exec ../../target/debug/hytte-server`,
      url: `http://localhost:${PORT}/api/v1/healthz`,
      reuseExistingServer: !CI,
      env: {
        HYTTE_BIND: `127.0.0.1:${PORT}`,
        HYTTE_DATA_DIR: DATA_DIR,
        HYTTE_WEB_DIR: "dist",
        HYTTE_TRUSTED_PROXIES: "127.0.0.1/32",
        HYTTE_CALENDAR_NETWORKS: "127.0.0.1/32",
        HYTTE_GOOGLE_URL: `http://127.0.0.1:${GOOGLE_PORT}`,
        HYTTE_ADMIN_EMAIL: ADMIN.email,
        HYTTE_ADMIN_PASSWORD: ADMIN.password,
      },
    },
    {
      command: `../../target/debug/fake-google 127.0.0.1:${GOOGLE_PORT}`,
      port: Number(GOOGLE_PORT),
      reuseExistingServer: !CI,
    },
    {
      command: `node e2e/https.ts ${HTTPS_PORT} ${PORT}`,
      url: `https://localhost:${HTTPS_PORT}/api/v1/healthz`,
      ignoreHTTPSErrors: true,
      reuseExistingServer: !CI,
    },
  ],
});
