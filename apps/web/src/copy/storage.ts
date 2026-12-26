import { type DBSchema, openDB } from "idb";

import type { User } from "../session";
import type { Copy, Inbox, Project } from "./copy";

interface Schema extends DBSchema {
  account: { key: "account"; value: { user: User; inbox: Inbox } };
  projects: { key: string; value: Project };
}

const database = openDB<Schema>("hytte", 1, {
  upgrade(db) {
    db.createObjectStore("account");
    db.createObjectStore("projects", { keyPath: "id" });
  },
});

export async function load(): Promise<{ user: User; copy: Copy } | null> {
  const tx = (await database).transaction(["account", "projects"]);
  const [account, projects] = await Promise.all([
    tx.objectStore("account").get("account"),
    tx.objectStore("projects").getAll(),
  ]);
  if (account === undefined) return null;
  const { user, inbox } = account;
  return { user, copy: { ownerId: user.id, projects, inbox } };
}

export async function save(user: User, previous: Copy, next: Copy) {
  const tx = (await database).transaction(["account", "projects"], "readwrite");
  const projects = tx.objectStore("projects");
  const kept = new Set(next.projects.map(({ id }) => id));
  await Promise.all([
    tx.objectStore("account").put({ user, inbox: next.inbox }, "account"),
    ...next.projects
      .filter((project) => !previous.projects.includes(project))
      .map((project) => projects.put(project)),
    ...previous.projects.filter(({ id }) => !kept.has(id)).map(({ id }) => projects.delete(id)),
    tx.done,
  ]);
}

export async function clear() {
  const tx = (await database).transaction(["account", "projects"], "readwrite");
  await Promise.all([
    tx.objectStore("account").clear(),
    tx.objectStore("projects").clear(),
    tx.done,
  ]);
}
