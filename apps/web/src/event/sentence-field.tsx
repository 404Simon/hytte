import { useId, useState } from "react";

import { useTexts } from "../texts";
import { useToday } from "../time/clock";
import { type Day, startOfWeek, weekFrom } from "../time/days";
import { useFormat } from "../time/format";
import { dayOf } from "../time/moments";
import { readSentence, type When } from "../wasm/hytte_wasm";
import { differs, type Draft, follow } from "./draft";
import { ImportButton } from "./import-button";

interface Props {
  draft: Draft;
  day: Day;
  onChange: (draft: Draft) => void;
}

export function SentenceField({ draft, day, onChange }: Props) {
  const { editor, sentence: words } = useTexts();
  const format = useFormat();
  const today = useToday();
  const hint = useId();
  const [text, setText] = useState("");
  const [when, setWhen] = useState<When | null>(null);
  const week = weekFrom(startOfWeek(today));

  function read(next: string) {
    const { title, when: found } = readSentence(next, today, day, {
      ...words,
      weekdays: week.map(format.weekday),
      shortWeekdays: week.map(format.shortWeekday),
    });
    setText(next);
    setWhen(found);
    onChange({
      ...(found && differs(found, when) ? follow(draft, found) : draft),
      title: title === "" ? next.trim() : title,
    });
  }

  return (
    <div>
      <input
        data-initial-focus
        required
        aria-label={editor.title}
        aria-describedby={hint}
        placeholder={editor.example}
        autoComplete="off"
        value={text}
        onChange={({ target }) => read(target.value)}
        className="poster w-full bg-transparent py-1 text-4xl outline-none placeholder:text-faint placeholder:opacity-75"
      />
      <p id={hint} className="mt-1 text-soft">
        {when
          ? [
              draft.title,
              format.longDay(dayOf(draft.start)),
              !draft.allDay && format.time(draft.start),
            ]
              .filter(Boolean)
              .join(" · ")
          : editor.hint}
      </p>
      <ImportButton />
    </div>
  );
}
