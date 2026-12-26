import { create } from "zustand";

import { api, ApiError, type Schemas } from "./api/client";

export type User = Schemas["User"];

export const useSession = create<{ user?: User | null }>(() => ({}));

export function signedIn(user: User | undefined) {
  useSession.setState({ user: user ?? null });
}

export async function currentUser(): Promise<User | null> {
  const { user } = useSession.getState();
  if (user !== undefined) return user;
  const restored = await fetchUser();
  useSession.setState({ user: restored });
  return restored;
}

async function fetchUser(): Promise<User | null> {
  try {
    const { data } = await api.GET("/auth/me");
    return data ?? null;
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) return null;
    throw error;
  }
}

export async function logOut() {
  await api.POST("/auth/logout");
  useSession.setState({ user: null });
}
