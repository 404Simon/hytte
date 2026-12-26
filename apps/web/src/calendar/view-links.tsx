import { Link, useLocation } from "@tanstack/react-router";
import { CalendarDays, Columns3, List, type LucideIcon } from "lucide-react";

import { useTexts } from "../texts";
import { useCalendar, type View, VIEWS } from "./use-calendar";

const ICONS: Record<View, LucideIcon> = { month: CalendarDays, week: Columns3, agenda: List };

interface Props {
  className: string;
  icons?: boolean;
  labels?: boolean;
}

export function ViewLinks({ className, icons = false, labels = false }: Props) {
  const { calendar } = useTexts();
  const { pathname } = useLocation();
  const { day, today, view } = useCalendar();
  return VIEWS.map((name) => {
    const Icon = ICONS[name];
    return (
      <Link
        key={name}
        to="/"
        search={day === today ? { view: name } : { view: name, day }}
        viewTransition
        aria-label={calendar.views[name]}
        aria-current={pathname === "/" && view === name ? "page" : undefined}
        className={className}
      >
        {icons && <Icon size={22} />}
        {labels && calendar.views[name]}
      </Link>
    );
  });
}
