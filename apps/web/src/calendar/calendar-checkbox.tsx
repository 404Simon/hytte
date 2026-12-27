import type { Calendar } from "../copy/copy";
import { tones } from "./tones";

interface Props {
  calendar: Calendar;
  checked: boolean;
  onChange: () => void;
}

export function CalendarCheckbox({ calendar, checked, onChange }: Props) {
  return (
    <label
      className="calendar-color relative flex cursor-pointer items-center gap-3 rounded-xl px-2.5 py-1.5 text-soft hover:bg-hover has-focus-visible:outline-2 has-focus-visible:outline-accent"
      style={tones(calendar)}
    >
      <input type="checkbox" checked={checked} onChange={onChange} className="peer sr-only" />
      <span className="size-3.5 shrink-0 rounded-[5px] inset-ring-2 inset-ring-(--bar) transition peer-checked:bg-(--bar)" />
      <span className="truncate text-faint peer-checked:text-soft">{calendar.name}</span>
    </label>
  );
}
