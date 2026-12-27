import { api, ApiError, OfflineError, required, type Schemas } from "../api/client";
import { endSession, useSession } from "../session";
import { applyChanges, type Copy, EMPTY, type Project, useCopy } from "./copy";
import { save } from "./storage";

let running: Promise<void> = Promise.resolve();
let queued: Promise<void> | undefined;

export function sync(): Promise<void> {
  queued ??= Promise.allSettled([running]).then(() => {
    queued = undefined;
    running = pull();
    return running;
  });
  return queued;
}

export async function change<T>(request: Promise<T>): Promise<T> {
  const answer = await request;
  await trySync();
  return answer;
}

export async function trySync(): Promise<boolean> {
  try {
    await sync();
    return true;
  } catch (error) {
    if (error instanceof OfflineError || error instanceof ApiError) return false;
    throw error;
  }
}

async function pull() {
  const known = useCopy.getState();
  try {
    const [user, projects, inbox, sidebar] = await Promise.all([
      required(api.GET("/auth/me")),
      required(api.GET("/projects")),
      required(api.GET("/inbox")),
      required(api.GET("/sidebar")),
    ]);
    const previous = known.ownerId === user.id ? known : EMPTY;
    const next: Copy = {
      ownerId: user.id,
      projects: await Promise.all(projects.map((project) => update(project, previous))),
      inbox,
      sidebar,
    };
    if (useSession.getState().user?.id !== user.id) return;
    useSession.setState({ user });
    useCopy.setState(next);
    await save(user, previous, next);
  } catch (error) {
    if (!(error instanceof ApiError && error.status === 401)) throw error;
    await endSession();
  }
}

async function update(project: Schemas["Project"], { projects }: Copy): Promise<Project> {
  const known = projects.find(({ id }) => id === project.id);
  if (known?.revision === project.revision) {
    const unchanged = known.role === project.role && nameOf(known) === nameOf(project);
    return unchanged ? known : { ...known, ...project };
  }
  const changes = await required(
    api.GET("/projects/{id}/changes", {
      params: { path: { id: project.id }, query: { since: known?.revision ?? 0 } },
    }),
  );
  return applyChanges(project, known, changes);
}

function nameOf(project: Schemas["Project"]) {
  return project.kind === "shared" ? project.name : null;
}
