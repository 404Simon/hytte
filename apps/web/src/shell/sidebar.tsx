import { Link } from "@tanstack/react-router";
import { clsx } from "clsx";
import { UserRound } from "lucide-react";
import { useEffect, useEffectEvent, useRef } from "react";

import { MiniMonth } from "../calendar/mini-month";
import { InboxLink } from "../inbox/inbox-link";
import { SearchButton } from "../search/search-button";
import { useTexts } from "../texts";
import { Logo } from "../ui/logo";
import { PHONE, useMedia } from "../ui/use-media";
import { IncompleteMark } from "./incomplete-mark";
import { PanelButton } from "./panel-button";
import { usePanel } from "./panels";
import { ProjectNav } from "./project-nav";
import { useSidebar } from "./use-sidebar";

const ITEM =
  "flex h-10 w-full items-center gap-3 overflow-hidden rounded-xl px-[9px] font-semibold whitespace-nowrap text-soft hover:bg-hover aria-[current=page]:bg-hover aria-[current=page]:text-ink pointer-coarse:h-11 *:shrink-0";
const FADING =
  "transition-[opacity,visibility] duration-200 group-data-collapsed/sidebar:invisible group-data-collapsed/sidebar:opacity-0 fold:w-57 shrink-0";

export function Sidebar() {
  const { settings, sidebar } = useTexts();
  const phone = useMedia(PHONE);
  const docked = usePanel("sidebar");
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
      aria-label={sidebar.title}
      data-collapsed={(!phone && !docked) || undefined}
      className={clsx(
        "group/sidebar flex min-h-0 flex-col gap-5 overflow-clip px-4.5 py-4 outline-none fold:w-66 fold:shrink-0 fold:transition-[width] fold:duration-300 fold:ease-out fold:data-collapsed:w-19 max-fold:absolute max-fold:inset-y-0 max-fold:left-0 max-fold:w-(--sidebar) max-fold:pt-[max(1rem,env(safe-area-inset-top))] max-fold:pb-[max(1rem,env(safe-area-inset-bottom))]",
        !open && "max-fold:invisible max-fold:transition-[visibility] max-fold:duration-400",
      )}
    >
      <div className="grid gap-3">
        <div className="flex h-10 items-center gap-2.5">
          <PanelButton
            panel="sidebar"
            label={sidebar.title}
            className="relative shrink-0 text-soft hover:bg-hover hover:text-ink max-fold:hidden"
          >
            <IncompleteMark />
          </PanelButton>
          <Link
            to="/"
            className={`${FADING} ease-out hover:brightness-110 active:scale-97 fold:w-auto`}
          >
            <Logo />
          </Link>
        </div>
        <SearchButton label className={`${ITEM} max-fold:hidden`} />
      </div>
      <div className={`${FADING} max-fold:hidden`}>
        <MiniMonth />
      </div>
      <div className={`${FADING} flex min-h-0 flex-1 flex-col`}>
        <ProjectNav />
      </div>
      <div>
        <InboxLink label className={`${ITEM} max-fold:hidden`} />
        <Link to="/settings" className={ITEM}>
          <UserRound size={22} />
          {settings.title}
        </Link>
      </div>
    </aside>
  );
}
