import { create } from "zustand";

import { api, ApiError, type Schemas } from "./api/client";

export type User = Schemas["User"];

export const useSession = create<{ user: User | null }>(() => ({ user: null }));

export function signedIn(user: User | undefined) {
  useSession.setState({ user: user ?? null });
}

export async function restoreSession() {
  try {
    const { data } = await api.GET("/auth/me");
    signedIn(data);
  } catch (error) {
    if (!(error instanceof ApiError && error.status === 401)) throw error;
  }
}

export async function logOut() {
  await api.POST("/auth/logout");
  useSession.setState({ user: null });
}
