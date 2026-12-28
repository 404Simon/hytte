import { api, ApiError, required } from "../api/client";

export const RETURN_PATH = "/connect-google";

export function appLink(search: string): string | null {
  const isFromApp = new URLSearchParams(search).get("state")?.startsWith("app.") === true;
  return isFromApp ? `hytte:/${RETURN_PATH}${search}` : null;
}

export async function openGoogleLogin() {
  const body = { redirectUri: `${location.origin}${RETURN_PATH}` };
  const { url } = await required(api.POST("/google/login", { body }));
  location.assign(url);
}

export async function connectAccount(search: string): Promise<string | { status: number | null }> {
  const answer = new URLSearchParams(search);
  const [state, code] = [answer.get("state"), answer.get("code")];
  if (state === null || code === null) return { status: null };
  try {
    const { id } = await required(api.POST("/google/accounts", { body: { state, code } }));
    return id;
  } catch (failure) {
    if (failure instanceof ApiError) return { status: failure.status };
    throw failure;
  }
}
