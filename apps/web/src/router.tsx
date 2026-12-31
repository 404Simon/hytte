import {
  createRootRoute,
  createRoute,
  createRouter,
  Navigate,
  Outlet,
  redirect,
} from "@tanstack/react-router";
import { useEffect } from "react";

import { AdminPage } from "./admin/admin-page";
import { AdminProjectPage } from "./admin/admin-project-page";
import { type Place, VIEWS } from "./calendar/use-calendar";
import { CalendarPage } from "./calendar/calendar-page";
import { isDay } from "./time/days";
import { useCopy } from "./copy/copy";
import { sync } from "./copy/sync";
import { InboxPage } from "./inbox/inbox-page";
import { ErrorPage } from "./pages/error";
import { ForgotPasswordPage } from "./pages/forgot-password";
import { claimInvite, findInvite, InvitePage } from "./pages/invite";
import { LoginPage } from "./pages/login";
import { ResetPasswordPage } from "./pages/reset-password";
import { SettingsPage } from "./pages/settings";
import { ProjectPage } from "./project/project-page";
import { loadFonts } from "./fonts";
import { appLink, connectAccount, RETURN_PATH } from "./google/connect";
import { ConnectGooglePage } from "./google/connect-google-page";
import { ReturnToAppPage } from "./google/return-to-app-page";
import { currentUser, useSession } from "./session";
import { Shell } from "./shell/shell";
import { useLanguage } from "./texts";
import loadRepetitions from "./wasm/hytte_wasm";

const root = createRootRoute({
  beforeLoad: async () => {
    const [user] = await Promise.all([currentUser(), loadFonts()]);
    return { user };
  },
  component: function Root() {
    const language = useLanguage();
    useEffect(() => {
      document.documentElement.lang = language;
    }, [language]);
    return <Outlet />;
  },
});

const members = createRoute({
  getParentRoute: () => root,
  id: "members",
  beforeLoad: ({ context: { user } }) => {
    if (user === null) throw redirect({ to: "/login" });
  },
  loader: {
    staleReloadMode: "blocking",
    handler: async ({ context: { user } }) => {
      const synced = useCopy.getState().ownerId === user?.id;
      await Promise.all([loadRepetitions(), !synced && sync()]);
    },
  },
  component: Shell,
});

const guests = createRoute({
  getParentRoute: () => root,
  id: "guests",
  beforeLoad: ({ context: { user } }) => {
    if (user !== null) throw redirect({ to: "/" });
  },
});

const home = createRoute({
  getParentRoute: () => members,
  path: "/",
  validateSearch: ({ view, day, event }: Record<string, unknown>): Place => {
    const known = VIEWS.find((name) => name === view);
    return {
      ...(known && { view: known }),
      ...(isDay(day) && { day }),
      ...(typeof event === "string" && { event }),
    };
  },
  component: CalendarPage,
});

const settings = createRoute({
  getParentRoute: () => members,
  path: "/settings",
  validateSearch: ({ google }: Record<string, unknown>): { google?: string } =>
    typeof google === "string" ? { google } : {},
  component: function Settings() {
    const { user } = useSession();
    const { google } = settings.useSearch();
    return user && <SettingsPage user={user} googleAccount={google} />;
  },
});

const connectGoogle = createRoute({
  getParentRoute: () => root,
  path: RETURN_PATH,
  beforeLoad: ({ context: { user }, location: { searchStr } }) => {
    const link = appLink(searchStr);
    if (link === null && user === null) throw redirect({ to: "/login" });
    return { link };
  },
  loader: async ({ context: { link }, location: { searchStr } }) => {
    if (link !== null) return { link };
    const connected = await connectAccount(searchStr);
    if (typeof connected === "string") {
      throw redirect({ to: "/settings", search: { google: connected }, replace: true });
    }
    return connected;
  },
  component: function ConnectGoogle() {
    const answer = connectGoogle.useLoaderData();
    return "link" in answer ? (
      <ReturnToAppPage link={answer.link} />
    ) : (
      <ConnectGooglePage status={answer.status} />
    );
  },
});

const inbox = createRoute({ getParentRoute: () => members, path: "/inbox", component: InboxPage });

const admins = createRoute({
  getParentRoute: () => members,
  id: "admins",
  beforeLoad: ({ context: { user } }) => {
    if (user?.role !== "admin") throw redirect({ to: "/" });
  },
});

const admin = createRoute({ getParentRoute: () => admins, path: "/admin", component: AdminPage });

const adminProject = createRoute({
  getParentRoute: () => admins,
  path: "/admin/projects/$id",
  component: function AdminProject() {
    return <AdminProjectPage id={adminProject.useParams().id} />;
  },
});

const project = createRoute({
  getParentRoute: () => members,
  path: "/projects/$id",
  component: function ProjectDetails() {
    const { id } = project.useParams();
    const found = useCopy(({ projects }) =>
      projects.find((known: { id: string }) => known.id === id),
    );
    return found ? <ProjectPage key={id} project={found} /> : <Navigate to="/" replace />;
  },
});

const login = createRoute({ getParentRoute: () => guests, path: "/login", component: LoginPage });

const forgotPassword = createRoute({
  getParentRoute: () => guests,
  path: "/forgot-password",
  component: ForgotPasswordPage,
});

const resetPassword = createRoute({
  getParentRoute: () => root,
  path: "/reset-password",
  component: ResetPasswordPage,
});

const invite = createRoute({
  getParentRoute: () => root,
  path: "/invite",
  beforeLoad: async ({ context: { user }, location }) => {
    if (user === null) return;
    await claimInvite(location.hash);
    throw redirect({ to: "/" });
  },
  loader: ({ location }) => findInvite(location.hash),
  component: function Invite() {
    return <InvitePage invite={invite.useLoaderData()} />;
  },
});

export const router = createRouter({
  routeTree: root.addChildren([
    members.addChildren([
      home,
      settings,
      inbox,
      project,
      admins.addChildren([admin, adminProject]),
    ]),
    guests.addChildren([login, forgotPassword]),
    resetPassword,
    invite,
    connectGoogle,
  ]),
  defaultErrorComponent: ErrorPage,
});

useSession.subscribe(({ user }, previous) => {
  if (previous.user !== undefined && previous.user?.id !== user?.id) void router.invalidate();
});

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
