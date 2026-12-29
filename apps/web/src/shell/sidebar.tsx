import { Link } from "@tanstack/react-router";
import { clsx } from "clsx";
import { UserRound } from "lucide-react";
import { useEffect, useEffectEvent, useRef } from "react";

import { MiniMonth } from "../calendar/mini-month";
import { InboxLink } from "../inbox/inbox-link";
import { SearchButton } from "../search/search-button";
import { useTexts } from "../texts";
import { Logo } from "../ui/logo";
import { ProjectNav } from "./project-nav";
import { useSidebar } from "./use-sidebar";

const ITEM =
  "flex items-center gap-3 rounded-xl p-2.5 max-desktop:py-3 font-semibold text-soft hover:bg-hover aria-[current=page]:bg-hover aria-[current=page]:text-ink";

export function Sidebar() {
  const { settings } = useTexts();
  const { open, close } = useSidebar();
  const aside = useRef<HTMLElement>(null);

  const onKeyDown = useEffectEvent(({ key, target }: KeyboardEvent) => {
    const inDialog = target instanceof Element && target.closest("[role=dialog]") !== null;
    if (key === "Escape" && !inDialog) close();
  });

  useEffect(() => {
    if (!open) return;
    aside.current?.focus();
    const listener = (event: KeyboardEvent) => onKeyDown(event);
    document.addEventListener("keydown", listener);
    return () => document.removeEventListener("keydown", listener);
  }, [open]);

  return (
    <aside
      ref={aside}
      tabIndex={-1}
      className={clsx(
        "flex min-h-0 flex-col gap-6 px-4 py-4 outline-none max-desktop:absolute max-desktop:inset-y-0 max-desktop:left-0 max-desktop:w-(--sidebar) max-desktop:pt-[max(1rem,env(safe-area-inset-top))] max-desktop:pb-[max(1rem,env(safe-area-inset-bottom))]",
        !open &&
          "max-desktop:invisible max-desktop:transition-[visibility] max-desktop:duration-400",
      )}
    >
      <div className="flex items-center justify-between">
        <Link to="/" className="transition ease-out hover:brightness-110 active:scale-97">
          <Logo />
        </Link>
        <SearchButton className="grid max-desktop:hidden size-10 place-items-center rounded-full text-soft hover:bg-hover" />
      </div>
      <div className="max-desktop:hidden">
        <MiniMonth />
      </div>
      <ProjectNav />
      <div>
        <InboxLink label className={`${ITEM} max-desktop:hidden`} />
        <Link to="/settings" className={ITEM}>
          <UserRound size={22} />
          {settings.title}
        </Link>
      </div>
    </aside>
  );
}
