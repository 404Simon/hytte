import { Link } from "@tanstack/react-router";
import { UserRound } from "lucide-react";

import { MiniMonth } from "../calendar/mini-month";
import { InboxLink } from "../inbox/inbox-link";
import { SearchButton } from "../search/search-button";
import { useTexts } from "../texts";
import { Logo } from "../ui/logo";
import { ProjectNav } from "./project-nav";

const ITEM =
  "flex items-center gap-3 rounded-xl p-2.5 font-semibold text-soft hover:bg-hover aria-[current=page]:bg-hover aria-[current=page]:text-ink";

export function Sidebar() {
  const { settings } = useTexts();
  return (
    <aside className="flex min-h-0 flex-col gap-6 px-4 py-4 max-desktop:hidden">
      <div className="flex items-center justify-between">
        <Link to="/" className="transition ease-out hover:brightness-110 active:scale-97">
          <Logo />
        </Link>
        <SearchButton className="grid size-10 place-items-center rounded-full text-soft hover:bg-hover" />
      </div>
      <MiniMonth />
      <ProjectNav />
      <div>
        <InboxLink label className={ITEM} />
        <Link to="/settings" className={ITEM}>
          <UserRound size={22} />
          {settings.title}
        </Link>
      </div>
    </aside>
  );
}
