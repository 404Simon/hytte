import type { Occurrence } from "../calendar/occurrences";
import { useMembers } from "../project/members";
import { useSession } from "../session";
import { fill, useTexts } from "../texts";
import { ErrorText } from "../ui/error-text";
import { AnswerButtons } from "./answer-buttons";
import { type Answer, answerOf, extrasOf, invited } from "./people";

interface Person {
  id: string;
  name: string;
  answer: Answer | null | undefined;
  notes?: string[];
}

export function Guests({ occurrence }: { occurrence: Occurrence }) {
  const { event: texts } = useTexts();
  const userId = useSession(({ user }) => user?.id);
  const { data: members = [], error } = useMembers(occurrence.project.id);
  if (error !== undefined) return <ErrorText>{error}</ErrorText>;
  const { event, calendar } = occurrence;
  const access = calendar.subscription?.access ?? "edit";
  const asksMembers = event.audience.kind === "chosen" || (members.length > 1 && access === "edit");
  const asked = asksMembers ? invited(members, occurrence) : [];
  const people = [
    ...(members.length > 1 ? asked : []).map(({ id, name }) => ({
      id,
      name,
      answer: answerOf(id, occurrence),
    })),
    ...(extrasOf(occurrence)?.guests ?? []).map((guest) => ({
      id: guest.email,
      name: guest.name ?? guest.email,
      answer: guest.answer,
      notes: [
        guest.optional ? texts.optional : "",
        guest.companions > 0 ? fill(texts.companions, { count: `${guest.companions}` }) : "",
        guest.comment,
      ].filter((note) => note !== ""),
    })),
  ];
  return (
    <>
      {userId !== undefined && asked.some(({ id }) => id === userId) && (
        <AnswerButtons
          eventId={event.id}
          date={event.schedule.repeat ? occurrence.date : null}
          current={answerOf(userId, occurrence)}
        />
      )}
      {people.length > 0 && <People people={people} />}
    </>
  );
}

function People({ people }: { people: Person[] }) {
  const { event: texts } = useTexts();
  return (
    <>
      <h3 className="mt-7 mb-2.5 text-sm font-bold text-soft">{texts.guests}</h3>
      <ul className="grid grid-cols-1 gap-2.5">
        {people.map(({ id, name, answer, notes = [] }) => (
          <li key={id} className="flex items-center gap-3 font-semibold">
            <span className="poster grid size-8 shrink-0 place-items-center rounded-full bg-(--slab) text-lg text-(--slab-ink)">
              {name.slice(0, 1).toUpperCase()}
            </span>
            <div className="min-w-0">
              <span className="block truncate">{name}</span>
              {notes.length > 0 && (
                <span className="block text-sm font-normal wrap-anywhere text-soft">
                  {notes.join(" · ")}
                </span>
              )}
            </div>
            <span className="ml-auto shrink-0 text-sm text-soft">
              {texts.answered[answer ?? "none"]}
            </span>
          </li>
        ))}
      </ul>
    </>
  );
}
