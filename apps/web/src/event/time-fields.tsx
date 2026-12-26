import { useId } from "react";

import { useTexts } from "../texts";
import { dayOf, isMoment, type Moment, timeOf } from "../time/moments";
import { Toggle } from "../ui/toggle";
import { type Draft, moveTo } from "./draft";

interface Props {
  draft: Draft;
  onChange: (draft: Draft) => void;
}

export function TimeFields({ draft, onChange }: Props) {
  const { calendar, editor } = useTexts();
  const { allDay, start, end } = draft;
  return (
    <div className="grid gap-2">
      <Toggle
        label={calendar.allDay}
        checked={allDay}
        onChange={(next) => onChange({ ...draft, allDay: next })}
      />
      <MomentField
        label={editor.starts}
        allDay={allDay}
        value={start}
        onChange={(next) => onChange(moveTo(draft, next))}
      />
      <MomentField
        label={editor.ends}
        allDay={allDay}
        value={end}
        min={start}
        onChange={(next) => onChange({ ...draft, end: next })}
      />
    </div>
  );
}

interface MomentFieldProps {
  label: string;
  allDay: boolean;
  value: Moment;
  min?: Moment;
  onChange: (value: Moment) => void;
}

function MomentField({ label, allDay, value, onChange, min }: MomentFieldProps) {
  const id = useId();
  const shown = (moment: Moment) => (allDay ? dayOf(moment) : moment.slice(0, 16));
  return (
    <div className="flex items-center justify-between gap-3">
      <label htmlFor={id} className="font-semibold">
        {label}
      </label>
      <input
        id={id}
        type={allDay ? "date" : "datetime-local"}
        value={shown(value)}
        min={min === undefined ? undefined : shown(min)}
        required
        onChange={({ target }) => {
          const next = allDay ? `${target.value}T${timeOf(value)}:00` : `${target.value}:00`;
          if (isMoment(next)) onChange(next);
        }}
        className="h-11 rounded-2xl bg-hover px-4"
      />
    </div>
  );
}
