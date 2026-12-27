import { Link } from "@tanstack/react-router";
import { UserRound } from "lucide-react";

import { MiniMonth } from "../calendar/mini-month";
import { toggleCalendar, useHiddenCalendars } from "../calendar/hidden-calendars";
import { tones } from "../calendar/tones";
import type { Calendar } from "../copy/copy";
import { InboxLink } from "../inbox/inbox-link";
import { CreateProject } from "../project/create-project";
import { useProjectName } from "../project/use-project-name";
import { useSortedProjects } from "../project/use-sorted-projects";
import { SearchButton } from "../search/search-button";
import { useTexts } from "../texts";
import { Logo } from "../ui/logo";

const ITEM =
  "flex items-center gap-3 rounded-xl p-2.5 font-semibold text-soft hover:bg-hover aria-[current=page]:bg-hover aria-[current=page]:text-ink";

export function Sidebar() {
  const { settings } = useTexts();
  const projects = useSortedProjects();
  const name = useProjectName();
  return (
    <aside className="flex min-h-0 flex-col gap-6 px-4 py-4 max-desktop:hidden">
      <div className="flex items-center justify-between">
        <Link to="/" className="transition ease-out hover:brightness-110 active:scale-97">
          <Logo />
        </Link>
        <SearchButton className="grid size-10 place-items-center rounded-full text-soft hover:bg-hover" />
      </div>
      <MiniMonth />
      <nav className="min-h-0 flex-1 space-y-4 overflow-auto">
        {projects.map((project) => (
          <section key={project.id} aria-label={name(project)}>
            <h2 className="pb-0.5 text-sm font-bold">
              <Link
                to="/projects/$id"
                params={{ id: project.id }}
                className="block truncate rounded-xl px-2.5 py-1.5 hover:bg-hover aria-[current=page]:bg-hover"
              >
                {name(project)}
              </Link>
            </h2>
            <ul>
              {project.calendars.map((calendar) => (
                <CalendarRow key={calendar.id} calendar={calendar} />
              ))}
            </ul>
          </section>
        ))}
        <CreateProject />
      </nav>
      <div>
        <InboxLink label className={ITEM} />
        <Link to="/settings" className={ITEM}>
          <UserRound size={22} />
          {settings.title}
        </Link>
      </div>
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
