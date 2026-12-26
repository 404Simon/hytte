import { api } from "../api/client";
import type { EventId } from "../api/schema";
import { change } from "../copy/sync";
import type { Day } from "../time/days";
import { useTexts } from "../texts";
import { ErrorText } from "../ui/error-text";
import { useAction } from "../ui/use-action";
import type { Answer } from "./people";

const ANSWERS: Answer[] = ["yes", "maybe", "no"];

interface Props {
  eventId: EventId;
  date: Day | null;
  current?: Answer | undefined;
}

export function AnswerButtons({ eventId: id, date, current }: Props) {
  const { event: texts } = useTexts();
  const { run, pending, error } = useAction();

  function give(answer: Answer) {
    const body = { answer };
    return change(
      date === null
        ? api.PUT("/events/{id}/answer", { params: { path: { id } }, body })
        : api.PUT("/events/{id}/occurrences/{date}/answer", {
            params: { path: { id, date } },
            body,
          }),
    );
  }

  return (
    <>
      <div className="mt-6 flex gap-2">
        {ANSWERS.map((answer) => (
          <button
            key={answer}
            type="button"
            disabled={pending}
            aria-pressed={answer === current}
            onClick={() => run(() => give(answer))}
            className="h-11 flex-1 rounded-full bg-panel/55 font-bold transition ease-out not-aria-pressed:hover:bg-panel/75 active:scale-97 aria-pressed:bg-(--slab-ink) aria-pressed:text-(--slab)"
          >
            {texts.answers[answer]}
          </button>
        ))}
      </div>
      <ErrorText>{error}</ErrorText>
    </>
  );
}
