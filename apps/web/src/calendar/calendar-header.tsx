import { clsx } from "clsx";
import { ChevronLeft, ChevronRight, PanelLeft } from "lucide-react";

import { CreateButton } from "../event/create-button";
import { Landscape } from "../landscape/landscape";
import { SearchButton } from "../search/search-button";
import { SidebarButton } from "../shell/sidebar-button";
import { fill, useTexts } from "../texts";
import { monthOf, weekNumber, yearOf } from "../time/days";
import { useFormat } from "../time/format";
import { PHONE, useMedia } from "../ui/use-media";
import { useCalendar } from "./use-calendar";
import { ViewLinks } from "./view-links";

const PILL = "flex h-10 items-center rounded-full bg-panel/80";
const ROUND = "grid size-10 place-items-center rounded-full transition-colors hover:bg-ink/12";

export function CalendarHeader() {
  const { calendar } = useTexts();
  const { day, today, show, step } = useCalendar();
  return (
    <header className="relative h-42 shrink-0 desktop:h-46 desktop:short:h-38">
      <Landscape month={monthOf(day)} className="absolute inset-0" />
      <div className="absolute inset-x-4 top-3.5 z-1 flex justify-between">
        <div className="flex gap-2">
          <SidebarButton className={`${PILL} ${ROUND} fold:hidden`}>
            <PanelLeft size={20} />
          </SidebarButton>
          <div className={PILL}>
            <button
              type="button"
              aria-label={calendar.back}
              onClick={() => step(-1)}
              className={ROUND}
            >
              <ChevronLeft size={20} />
            </button>
            <button
              type="button"
              onClick={() => show(today)}
              className="h-10 rounded-full px-3 text-sm font-bold transition-colors hover:bg-ink/12"
            >
              {calendar.today}
            </button>
            <button
              type="button"
              aria-label={calendar.forward}
              onClick={() => step(1)}
              className={ROUND}
            >
              <ChevronRight size={20} />
            </button>
          </div>
        </div>
        <SearchButton className={`${PILL} ${ROUND} fold:hidden`} />
        <div className="flex gap-2 max-desktop:hidden">
          <nav className={`${PILL} p-[3px]`}>
            <ViewLinks
              labels
              className="flex h-8.5 items-center rounded-full px-4 text-sm font-bold text-soft transition-colors not-aria-[current=page]:hover:bg-ink/12 not-aria-[current=page]:hover:text-ink aria-[current=page]:bg-ink aria-[current=page]:text-panel"
            />
          </nav>
          <CreateButton
            label
            className="flex h-10 items-center gap-1.5 rounded-full pr-4.5 pl-3 text-sm font-bold"
          />
        </div>
      </div>
      <h1 className="poster absolute bottom-7 left-5 text-6xl fold:text-7xl desktop:bottom-8 desktop:left-7 desktop:text-[5.25rem] desktop:short:bottom-7 desktop:short:text-7xl">
        <Title />
      </h1>
    </header>
  );
}

function Title() {
  const { calendar } = useTexts();
  const { month } = useFormat();
  const phone = useMedia(PHONE);
  const { day, today, view } = useCalendar();
  const year = String(yearOf(day));
  const [title, detail] =
    view === "week" && !phone
      ? [fill(calendar.weekNumber, { number: String(weekNumber(day)) }), month(day)]
      : [month(day), year];
  return (
    <>
      {title}{" "}
      <span
        className={clsx("opacity-60", detail === String(yearOf(today)) && "max-desktop:hidden")}
      >
        {detail}
      </span>
    </>
  );
}
