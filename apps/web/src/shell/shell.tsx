import { Outlet } from "@tanstack/react-router";

import { useConnection, useLiveUpdates } from "../copy/live";
import { InvitePrompt } from "../pages/invite-prompt";
import { useTexts } from "../texts";
import { Sidebar } from "./sidebar";

export function Shell() {
  useLiveUpdates();
  const { online } = useConnection();
  const { connection } = useTexts();
  return (
    <div className="grid h-full desktop:grid-cols-[264px_1fr] desktop:py-2.5 desktop:pr-2.5">
      <Sidebar />
      <div className="relative min-w-0 overflow-auto bg-panel desktop:rounded-3xl">
        <Outlet />
        {!online && (
          <output className="fixed bottom-24 left-1/2 -translate-x-1/2 rounded-full bg-ink px-5 py-2.5 font-semibold whitespace-nowrap text-panel desktop:bottom-6">
            {connection.offline}
          </output>
        )}
      </div>
      <InvitePrompt />
    </div>
  );
}
