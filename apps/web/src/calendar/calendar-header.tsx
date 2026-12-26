import { Link } from "@tanstack/react-router";
import { clsx } from "clsx";
import { ChevronLeft, ChevronRight, UserRound } from "lucide-react";

import { CreateButton } from "../event/create-button";
import { Landscape } from "../landscape/landscape";
import { fill, useTexts } from "../texts";
import { monthOf, weekNumber, yearOf } from "../time/days";
import { useFormat } from "../time/format";
import { PHONE, useMedia } from "../ui/use-media";
import { useCalendar } from "./use-calendar";
import { ViewLinks } from "./view-links";

const GLASS = "flex h-10 items-center rounded-full bg-panel/70 backdrop-blur-lg";
const ROUND = "grid size-10 place-items-center rounded-full";

export function CalendarHeader() {
  const { calendar, settings } = useTexts();
  const { day, today, view, show, step } = useCalendar();
  const low = view === "week";
  return (
    <header
      className={clsx(
        "relative shrink-0 transition-[height] duration-400 ease-out",
        low ? "h-38" : "h-51.5 fold:max-desktop:h-42.5 desktop:h-53 desktop:short:h-38",
      )}
    >
      <Landscape month={monthOf(day)} className="absolute inset-0" />
      <div className="absolute inset-x-4 top-3.5 z-1 flex justify-between">
        <div className={GLASS}>
          <button
            type="button"
            aria-label={calendar.back}
            onClick={() => step(-1)}
            className={ROUND}
          >
            <ChevronLeft size={20} />
          </button>
          <button type="button" onClick={() => show(today)} className="px-1.5 text-sm font-bold">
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
        <Link
          to="/settings"
          aria-label={settings.title}
          className={`${GLASS} ${ROUND} fold:hidden`}
        >
          <UserRound size={20} />
        </Link>
        <div className="flex gap-2 max-desktop:hidden">
          <nav className={`${GLASS} p-[3px]`}>
            <ViewLinks
              labels
              className="flex h-8.5 items-center rounded-full px-4 text-sm font-bold text-soft aria-[current=page]:bg-ink aria-[current=page]:text-panel"
            />
          </nav>
          <CreateButton
            label
            className="flex h-10 items-center gap-1.5 rounded-full pr-4.5 pl-3 text-sm font-bold"
          />
        </div>
      </div>
      <h1
        className={clsx(
          "poster absolute left-5 desktop:left-7",
          low
            ? "bottom-7 text-6xl desktop:text-7xl"
            : "bottom-9 text-6xl fold:text-7xl desktop:bottom-10.5 desktop:text-[5.75rem] desktop:short:bottom-7 desktop:short:text-7xl",
        )}
      >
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
