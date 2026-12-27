import type { Page } from "@playwright/test";
import createClient from "openapi-fetch";

import { required } from "../src/api/client";
import type { paths } from "../src/api/schema";

const SERVER = "http://localhost:4810/api/v1";

interface Credentials {
  email: string;
  password: string;
}

export const ADMIN: Credentials = { email: "ada@example.org", password: "correct horse" };

export async function logIn(page: Page, { email, password }: Credentials) {
  await page.getByLabel("Email").fill(email);
  await page.getByLabel("Password").fill(password);
  await page.getByRole("button", { name: "Log in" }).click();
}

export async function switchTo(page: Page, person: Credentials) {
  await page.context().clearCookies();
  await page.goto("/login");
  await logIn(page, person);
}

export function newClient() {
  const [first, second] = crypto.randomUUID().split("-", 2);
  return { "x-forwarded-for": `fd00:${first?.slice(0, 4)}:${first?.slice(4)}:${second}::1` };
}

function connect(headers?: { authorization: string }) {
  const api = createClient<paths>({ baseUrl: SERVER, headers: { ...newClient(), ...headers } });
  api.use({
    async onResponse({ request, response }) {
      if (!response.ok) {
        throw new Error(
          `${request.method} ${request.url}: ${response.status} ${await response.text()}`,
        );
      }
    },
  });
  return api;
}

export async function apiOf(person: Credentials) {
  const { email, password } = person;
  const { token } = await required(connect().POST("/auth/login", { body: { email, password } }));
  return connect({ authorization: `Bearer ${token}` });
}

export function uniqueEmail(name: string) {
  return `${name.toLowerCase()}-${crypto.randomUUID()}@example.org`;
}

export async function createPerson(name: string) {
  const person = { name, email: uniqueEmail(name), password: "battery staple" };
  const admin = await apiOf(ADMIN);
  const { id } = await required(admin.POST("/users", { body: person }));
  return { ...person, id };
}

export async function inviteToProject(name: string, email: string) {
  const admin = await apiOf(ADMIN);
  const { id } = await required(admin.POST("/projects", { body: { name } }));
  return required(
    admin.POST("/projects/{id}/invites", {
      params: { path: { id } },
      body: { email, role: "editor" },
    }),
  );
}
