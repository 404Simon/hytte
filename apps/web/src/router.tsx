import {
  createRootRoute,
  createRoute,
  createRouter,
  Outlet,
  redirect,
} from "@tanstack/react-router";
import { useEffect } from "react";

import { HomePage } from "./pages/home";
import { LoginPage } from "./pages/login";
import { useSession } from "./session";
import { useLanguage } from "./texts";

const root = createRootRoute({ component: Root });

function Root() {
  const language = useLanguage();
  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);
  return <Outlet />;
}

const members = createRoute({
  getParentRoute: () => root,
  id: "members",
  beforeLoad: () => {
    if (useSession.getState().user === null) throw redirect({ to: "/login" });
  },
});

const guests = createRoute({
  getParentRoute: () => root,
  id: "guests",
  beforeLoad: () => {
    if (useSession.getState().user !== null) throw redirect({ to: "/" });
  },
});

const home = createRoute({ getParentRoute: () => members, path: "/", component: HomePage });
const login = createRoute({ getParentRoute: () => guests, path: "/login", component: LoginPage });

export const router = createRouter({
  routeTree: root.addChildren([members.addChildren([home]), guests.addChildren([login])]),
});

useSession.subscribe(() => void router.invalidate());

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
