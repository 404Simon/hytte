import { create } from "zustand";

import { api, ApiError, required, type Schemas } from "./api/client";
import { EMPTY, useCopy } from "./copy/copy";
import { clear, load } from "./copy/storage";

export type User = Schemas["User"];

export const useSession = create<{ user?: User | null }>(() => ({}));

export async function currentUser(): Promise<User | null> {
  const { user } = useSession.getState();
  if (user !== undefined) return user;
  const saved = await load();
  if (saved !== null) useCopy.setState(saved.copy);
  const restored = saved?.user ?? (await fetchUser());
  useSession.setState({ user: restored });
  return restored;
}

async function fetchUser(): Promise<User | null> {
  try {
    return await required(api.GET("/auth/me"));
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) return null;
    throw error;
  }
}

export async function startSession(login: Promise<{ data?: { user: User } }>) {
  const { user } = await required(login);
  useSession.setState({ user });
}

export async function endSession() {
  await clear();
  useCopy.setState(EMPTY);
  useSession.setState({ user: null });
}

export async function logOut() {
  await api.POST("/auth/logout");
  await endSession();
}
