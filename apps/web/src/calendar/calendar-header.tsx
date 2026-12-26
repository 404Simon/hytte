import { Link } from "@tanstack/react-router";
import { clsx } from "clsx";
import { ChevronLeft, ChevronRight, UserRound } from "lucide-react";

import { Landscape } from "../landscape/landscape";
import { useTexts } from "../texts";
import { addMonths, monthOf, yearOf } from "../time/days";
import { useFormat } from "../time/format";
import { useDay } from "./use-day";

const GLASS = "flex h-10 items-center rounded-full bg-panel/70 backdrop-blur-lg";
const ROUND = "grid size-10 place-items-center rounded-full";

export function CalendarHeader() {
  const { calendar, settings } = useTexts();
  const { month } = useFormat();
  const { day, today, show, showMonth } = useDay();
  const year = yearOf(day);
  return (
    <header className="relative h-51.5 shrink-0 fold:max-desktop:h-42.5 desktop:h-53 desktop:short:h-38">
      <Landscape month={monthOf(day)} className="absolute inset-0" />
      <div className="absolute inset-x-4 top-3.5 flex justify-between">
        <div className={GLASS}>
          <button
            type="button"
            aria-label={calendar.back}
            onClick={() => showMonth(addMonths(day, -1))}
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
            onClick={() => showMonth(addMonths(day, 1))}
            className={ROUND}
          >
            <ChevronRight size={20} />
          </button>
        </div>
        <Link
          to="/settings"
          aria-label={settings.title}
          className={`${GLASS} ${ROUND} desktop:hidden`}
        >
          <UserRound size={20} />
        </Link>
      </div>
      <h1 className="poster absolute bottom-9 left-5 text-6xl fold:text-7xl desktop:bottom-10.5 desktop:left-7 desktop:text-[5.75rem] desktop:short:bottom-7 desktop:short:text-7xl">
        {month(day)}{" "}
        <span className={clsx("opacity-60", year === yearOf(today) && "max-desktop:hidden")}>
          {year}
        </span>
      </h1>
    </header>
  );
}
