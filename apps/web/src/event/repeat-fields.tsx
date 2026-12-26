import type { ReactNode } from "react";

import type { Schemas } from "../api/client";
import { useTexts } from "../texts";
import { addMonths, type Day, isDay } from "../time/days";
import { Field } from "../ui/field";
import { Select } from "../ui/select";
import { useRepeatText } from "./repeat";

type Repeat = Schemas["Repeat"];

const RULES = [
  "FREQ=DAILY",
  "FREQ=WEEKLY",
  "FREQ=WEEKLY;INTERVAL=2",
  "FREQ=MONTHLY",
  "FREQ=YEARLY",
];
const NEVER = { kind: "never" } as const;

interface Props {
  value: Repeat | null;
  firstDay: Day;
  onChange: (repeat: Repeat | null) => void;
}

export function RepeatFields({ value, firstDay, onChange }: Props) {
  const { editor } = useTexts();
  const repeatText = useRepeatText();
  const rules = new Set([...RULES, ...(value ? [value.rule] : [])]);
  const options: Record<string, string> = { "": editor.repeatsNever };
  for (const rule of rules) options[rule] = repeatText({ rule, end: NEVER });
  const ends: Record<Repeat["end"]["kind"], Repeat["end"]> = {
    never: NEVER,
    until: { kind: "until", date: addMonths(firstDay, 1) },
    count: { kind: "count", count: 10 },
  };

  return (
    <div className="grid gap-2">
      <Row label={editor.repeats}>
        <Select
          label={editor.repeats}
          options={options}
          value={value?.rule ?? ""}
          onChoose={(rule) => onChange(rule === "" ? null : { rule, end: value?.end ?? NEVER })}
        />
      </Row>
      {value && (
        <>
          <Row label={editor.repeatEnds}>
            <Select
              label={editor.repeatEnds}
              options={editor.repeatEnd}
              value={value.end.kind}
              onChoose={(kind) => onChange({ ...value, end: ends[kind] })}
            />
          </Row>
          {value.end.kind === "until" && (
            <Field
              label={editor.lastDay}
              type="date"
              value={value.end.date}
              min={firstDay}
              onChange={({ target }) => {
                const date = target.value;
                if (isDay(date)) onChange({ ...value, end: { kind: "until", date } });
              }}
              required
            />
          )}
          {value.end.kind === "count" && (
            <Field
              label={editor.howOften}
              type="number"
              min={1}
              value={value.end.count === 0 ? "" : value.end.count}
              onChange={({ target }) =>
                onChange({ ...value, end: { kind: "count", count: Number(target.value) } })
              }
              required
            />
          )}
        </>
      )}
    </div>
  );
}

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-3">
      <span className="font-semibold">{label}</span>
      {children}
    </div>
  );
}
