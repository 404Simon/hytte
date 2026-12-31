import type { Calendar } from "../copy/copy";
import { tones } from "./tones";

interface Props {
  calendar: Calendar;
  checked: boolean;
  onChange: () => void;
  onDoublePress?: () => void;
}

export function CalendarCheckbox({ calendar, checked, onChange, onDoublePress }: Props) {
  const isDoublePress = ({ button, detail }: Pick<MouseEvent, "button" | "detail">) =>
    onDoublePress !== undefined && button === 0 && detail === 2;
  return (
    <label
      className="calendar-color relative flex cursor-pointer items-center gap-3 rounded-xl px-2.5 py-1.5 pointer-coarse:py-3 text-soft hover:bg-hover has-focus-visible:outline-2 has-focus-visible:outline-accent"
      style={tones(calendar)}
    >
      <input
        type="checkbox"
        checked={checked}
        onChange={({ nativeEvent }) => {
          if (nativeEvent instanceof MouseEvent && isDoublePress(nativeEvent)) return;
          onChange();
        }}
        onMouseDown={(event) => {
          if (isDoublePress(event)) onDoublePress?.();
        }}
        className="peer absolute inset-0 cursor-pointer opacity-0"
      />
      <span className="size-3.5 pointer-coarse:size-5 pointer-coarse:rounded-[7px] shrink-0 rounded-[5px] inset-ring-2 inset-ring-(--bar) peer-checked:bg-(--bar)" />
      <span className="truncate text-faint peer-checked:text-soft">{calendar.name}</span>
    </label>
  );
}
