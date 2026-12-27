import type { Project } from "../copy/copy";
import { CalendarCheckbox } from "../calendar/calendar-checkbox";
import { useKnownGuests } from "../event/people";
import type { Member } from "../project/members";
import { useProjectName } from "../project/use-project-name";
import { useSortedProjects } from "../project/use-sorted-projects";
import { useTexts } from "../texts";
import { type Day, isDay } from "../time/days";
import { ErrorText } from "../ui/error-text";
import { Field } from "../ui/field";
import { Select } from "../ui/select";
import type { Filters } from "./filters";

interface Props {
  filters: Filters;
  members: Member[];
  membersError: string | undefined;
  onChange: (filters: Filters) => void;
}

export function FilterPanel({ filters, members, membersError, onChange }: Props) {
  const { search, event } = useTexts();
  const people = usePeople(members);
  const { from, to, email, answer, repetition } = filters;
  return (
    <div className="mb-5 grid gap-4 rounded-3xl bg-raised p-4">
      <CalendarFilter filters={filters} onChange={onChange} />
      <div className="grid grid-cols-2 gap-2">
        <Field
          label={search.from}
          type="date"
          value={from ?? ""}
          max={to ?? undefined}
          onChange={({ target }) => onChange({ ...filters, from: dayIn(target.value) })}
        />
        <Field
          label={search.to}
          type="date"
          value={to ?? ""}
          min={from ?? undefined}
          onChange={({ target }) => onChange({ ...filters, to: dayIn(target.value) })}
        />
      </div>
      <div className="grid gap-2 fold:grid-cols-3">
        <Select
          label={search.person}
          options={{ "": search.anyone, ...people }}
          value={email ?? ""}
          onChoose={(chosen) => onChange({ ...filters, email: chosen === "" ? null : chosen })}
        />
        <Select
          label={search.answer}
          options={{ any: search.anyAnswer, ...event.answered }}
          value={answer}
          onChoose={(chosen) => onChange({ ...filters, answer: chosen })}
        />
        <Select
          label={search.repetition}
          options={search.repetitions}
          value={repetition}
          onChoose={(chosen) => onChange({ ...filters, repetition: chosen })}
        />
      </div>
      <ErrorText>{membersError}</ErrorText>
    </div>
  );
}

function CalendarFilter({ filters, onChange }: Pick<Props, "filters" | "onChange">) {
  const { search } = useTexts();
  const nameOf = useProjectName();
  const projects = useSortedProjects().filter(({ calendars }) => calendars.length > 0);
  const chosen = new Set(filters.calendars);

  function choose({ calendars }: Pick<Project, "calendars">, picked: boolean) {
    const next = new Set(chosen);
    for (const { id } of calendars) {
      if (picked) next.add(id);
      else next.delete(id);
    }
    onChange({ ...filters, calendars: [...next] });
  }

  return (
    <fieldset>
      <legend className="mb-1.5 text-sm font-semibold text-soft">{search.calendars}</legend>
      <div className="grid gap-x-4 gap-y-3 fold:grid-cols-2">
        {projects.map((project) => {
          const complete = project.calendars.every(({ id }) => chosen.has(id));
          return (
            <div key={project.id}>
              <button
                type="button"
                aria-pressed={complete}
                onClick={() => choose(project, !complete)}
                className="block w-full truncate rounded-xl px-2.5 py-1.5 text-left text-sm font-bold hover:bg-hover"
              >
                {nameOf(project)}
              </button>
              {project.calendars.map((calendar) => (
                <CalendarCheckbox
                  key={calendar.id}
                  calendar={calendar}
                  checked={chosen.has(calendar.id)}
                  onChange={() => choose({ calendars: [calendar] }, !chosen.has(calendar.id))}
                />
              ))}
            </div>
          );
        })}
      </div>
    </fieldset>
  );
}

function usePeople(members: Member[]): Record<string, string> {
  const guests = useKnownGuests();
  const people = new Map([
    ...guests.map((email) => [email, email] as const),
    ...members.map(({ email, name }) => [email, `${name} (${email})`] as const),
  ]);
  return Object.fromEntries([...people].toSorted(([, a], [, b]) => a.localeCompare(b)));
}

function dayIn(value: string): Day | null {
  return isDay(value) ? value : null;
}
