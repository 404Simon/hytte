import createClient from "openapi-fetch";

import type { components, paths } from "./schema";

export type Schemas = components["schemas"];

const TIMEOUT = 30_000;

export class ApiError extends Error {
  readonly status: number;
  readonly retryAfterSeconds: number;

  constructor({ status, headers }: Response) {
    super(`The server answered with status ${status}`);
    this.status = status;
    this.retryAfterSeconds = Number(headers.get("retry-after"));
  }
}

export class OfflineError extends Error {}

async function send(request: Request): Promise<Response> {
  try {
    const response = await fetch(request, { signal: AbortSignal.timeout(TIMEOUT) });
    await response.clone().arrayBuffer();
    return response;
  } catch (cause) {
    throw new OfflineError("The server cannot be reached", { cause });
  }
}

export const api = createClient<paths>({
  baseUrl: "/api/v1",
  fetch: send,
  headers: { "x-session": "cookie" },
});

export async function required<T>(request: Promise<{ data?: T }>): Promise<T> {
  const { data } = await request;
  if (data === undefined) throw new Error("The server sent no content");
  return data;
}

api.use({
  onResponse({ response }) {
    if (!response.ok) throw new ApiError(response);
  },
});
