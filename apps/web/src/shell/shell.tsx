import { Outlet } from "@tanstack/react-router";
import { useEffect } from "react";

import { useConnection, useLiveUpdates } from "../copy/live";
import { Editor } from "../event/editor";
import { useFileDrop } from "../event/use-import";
import { InvitePrompt } from "../pages/invite-prompt";
import { renewDevice } from "../reminder/device";
import { Search } from "../search/search";
import { useSearchShortcut } from "../search/use-search";
import { useTexts } from "../texts";
import { Toaster } from "../ui/toast";
import { Rail } from "./rail";
import { Sidebar } from "./sidebar";
import { Stage } from "./stage";
import { Tabs } from "./tabs";

export function Shell() {
  useLiveUpdates();
  useSearchShortcut();
  useFileDrop();
  useEffect(() => void renewDevice(), []);
  const { online } = useConnection();
  const { connection } = useTexts();
  return (
    <div className="relative h-full overflow-clip [--rail:76px] [--sidebar:min(80vw,20rem)] [--slide:var(--sidebar)] fold:[--slide:calc(var(--sidebar)-var(--rail))] desktop:grid desktop:grid-cols-[264px_1fr] desktop:grid-rows-1">
      <Sidebar />
      <Stage>
        <Rail />
        <div className="relative min-w-0 overflow-auto bg-panel fold:rounded-3xl">
          <Outlet />
          {!online && (
            <output className="fixed bottom-24 left-1/2 -translate-x-1/2 rounded-full bg-ink px-5 py-2.5 font-semibold whitespace-nowrap text-panel desktop:bottom-6">
              {connection.offline}
            </output>
          )}
        </div>
        <Tabs />
      </Stage>
      <Toaster />
      <InvitePrompt />
      <Editor />
      <Search />
    </div>
  );
}
