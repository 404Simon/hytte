import { Link } from "@tanstack/react-router";
import { UserRound } from "lucide-react";

import { MiniMonth } from "../calendar/mini-month";
import { toggleCalendar, useHiddenCalendars } from "../calendar/hidden-calendars";
import { tones } from "../calendar/tones";
import { type Calendar, type Project, useCopy } from "../copy/copy";
import { useTexts } from "../texts";
import { Logo } from "../ui/logo";

export function Sidebar() {
  const { projects: texts, settings } = useTexts();
  const projects = useCopy((copy) => copy.projects);
  const name = (project: Project) => (project.kind === "personal" ? texts.personal : project.name);
  const sorted = projects.toSorted(
    (a, b) =>
      Number(b.kind === "personal") - Number(a.kind === "personal") ||
      name(a).localeCompare(name(b)),
  );
  return (
    <aside className="flex min-h-0 flex-col gap-6 px-4 py-4 max-desktop:hidden">
      <Logo />
      <MiniMonth />
      <nav className="min-h-0 flex-1 space-y-4 overflow-auto">
        {sorted.map((project) => (
          <section key={project.id} aria-label={name(project)}>
            <h2 className="px-2.5 pb-1.5 text-sm font-bold">{name(project)}</h2>
            <ul>
              {project.calendars.map((calendar) => (
                <CalendarRow key={calendar.id} calendar={calendar} />
              ))}
            </ul>
          </section>
        ))}
      </nav>
      <Link
        to="/settings"
        className="flex items-center gap-3 rounded-xl p-2.5 font-semibold text-soft hover:bg-hover"
      >
        <UserRound size={20} />
        {settings.title}
      </Link>
    </aside>
  );
}

function CalendarRow({ calendar }: { calendar: Calendar }) {
  const { hidden } = useHiddenCalendars();
  return (
    <li>
      <label
        className="calendar-color relative flex cursor-pointer items-center gap-3 rounded-xl px-2.5 py-1.5 text-soft hover:bg-hover has-focus-visible:outline-2 has-focus-visible:outline-accent"
        style={tones(calendar)}
      >
        <input
          type="checkbox"
          checked={!hidden.includes(calendar.id)}
          onChange={() => toggleCalendar(calendar.id)}
          className="peer sr-only"
        />
        <span className="size-3.5 shrink-0 rounded-[5px] inset-ring-2 inset-ring-(--bar) transition peer-checked:bg-(--bar)" />
        <span className="truncate text-faint peer-checked:text-soft">{calendar.name}</span>
      </label>
    </li>
  );
}
