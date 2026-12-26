import { ViewLinks } from "../calendar/view-links";
import { CreateButton } from "../event/create-button";
import { InboxLink } from "../inbox/inbox-link";

const ITEM =
  "grid flex-1 place-content-center justify-items-center rounded-full text-xs font-semibold text-soft aria-[current=page]:bg-hover aria-[current=page]:text-ink";

export function Tabs() {
  return (
    <nav className="fixed inset-x-3 bottom-[max(0.75rem,env(safe-area-inset-bottom))] z-5 flex h-16 gap-0.5 rounded-full bg-panel/85 p-1.5 shadow-2xl backdrop-blur-xl fold:hidden">
      <ViewLinks icons labels className={ITEM} />
      <InboxLink label className={ITEM} />
      <CreateButton className="grid size-13 shrink-0 place-items-center rounded-full" />
    </nav>
  );
}
