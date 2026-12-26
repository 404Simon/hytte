import { Link } from "@tanstack/react-router";
import { UserRound } from "lucide-react";

import { ViewLinks } from "../calendar/view-links";
import { useTexts } from "../texts";
import { LogoMark } from "../ui/logo";

const ITEM =
  "grid size-13 place-items-center rounded-[18px] text-soft hover:bg-hover aria-[current=page]:bg-hover aria-[current=page]:text-ink";

export function Rail() {
  const { settings } = useTexts();
  return (
    <nav className="flex flex-col items-center gap-2 py-4 max-fold:hidden desktop:hidden">
      <div className="mb-3">
        <LogoMark />
      </div>
      <ViewLinks icons className={ITEM} />
      <Link to="/settings" aria-label={settings.title} className={`${ITEM} mt-auto`}>
        <UserRound size={22} />
      </Link>
    </nav>
  );
}
