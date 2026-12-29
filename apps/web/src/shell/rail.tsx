import { Link } from "@tanstack/react-router";
import { UserRound } from "lucide-react";

import { ViewLinks } from "../calendar/view-links";
import { CreateButton } from "../event/create-button";
import { InboxLink } from "../inbox/inbox-link";
import { SearchButton } from "../search/search-button";
import { useTexts } from "../texts";
import { LogoMark } from "../ui/logo";
import { SidebarButton } from "./sidebar-button";

const ITEM =
  "grid size-13 place-items-center rounded-[18px] text-soft hover:bg-hover aria-[current=page]:bg-hover aria-[current=page]:text-ink";

export function Rail() {
  const { settings } = useTexts();
  return (
    <nav className="flex flex-col items-center gap-2 py-4 transition-opacity duration-200 group-data-open/stage:opacity-0 max-fold:hidden desktop:hidden">
      <SidebarButton className="mb-3 rounded-xl transition ease-out hover:brightness-110 active:scale-97">
        <LogoMark />
      </SidebarButton>
      <CreateButton className="mb-2 grid size-13 place-items-center rounded-[18px]" />
      <ViewLinks icons className={ITEM} />
      <SearchButton className={ITEM} />
      <InboxLink className={`${ITEM} mt-auto`} />
      <Link to="/settings" aria-label={settings.title} className={ITEM}>
        <UserRound size={22} />
      </Link>
    </nav>
  );
}
