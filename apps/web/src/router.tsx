import {
  createRootRoute,
  createRoute,
  createRouter,
  Outlet,
  redirect,
} from "@tanstack/react-router";
import { useEffect } from "react";

import { api } from "./api/client";
import { ErrorPage } from "./pages/error";
import { ForgotPasswordPage } from "./pages/forgot-password";
import { HomePage } from "./pages/home";
import { claimInvite, findInvite, InvitePage } from "./pages/invite";
import { InvitePrompt } from "./pages/invite-prompt";
import { LoginPage } from "./pages/login";
import { ResetPasswordPage } from "./pages/reset-password";
import { SettingsPage } from "./pages/settings";
import { currentUser, useSession } from "./session";
import { useLanguage } from "./texts";

const root = createRootRoute({
  beforeLoad: async () => ({ user: await currentUser() }),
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
    return { user };
  },
  loader: async () => {
    const { data } = await api.GET("/inbox");
    return data?.projectInvites ?? [];
  },
  component: function Members() {
    return (
      <>
        <Outlet />
        <InvitePrompt invites={members.useLoaderData()} />
      </>
    );
  },
});

const guests = createRoute({
  getParentRoute: () => root,
  id: "guests",
  beforeLoad: ({ context: { user } }) => {
    if (user !== null) throw redirect({ to: "/" });
  },
});

const home = createRoute({ getParentRoute: () => members, path: "/", component: HomePage });

const settings = createRoute({
  getParentRoute: () => members,
  path: "/settings",
  component: function Settings() {
    return <SettingsPage user={settings.useRouteContext().user} />;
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
    members.addChildren([home, settings]),
    guests.addChildren([login, forgotPassword]),
    resetPassword,
    invite,
  ]),
  defaultErrorComponent: ErrorPage,
});

useSession.subscribe((_, previous) => {
  if (previous.user !== undefined) void router.invalidate();
});

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
