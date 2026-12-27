import { useReminderText } from "./use-reminder-text";

const TIMED = [0, 10, 30, 60, 24 * 60];
const ALL_DAY = [-9 * 60, 6 * 60, 6 * 24 * 60 + 15 * 60];

interface Props {
  label: string;
  name: string;
  allDay: boolean;
  chosen: number[];
}

export function ReminderField({ label, name, allDay, chosen }: Props) {
  const reminderText = useReminderText();
  const offered = new Set([...(allDay ? ALL_DAY : TIMED), ...chosen]);
  return (
    <fieldset>
      <legend className="mb-1.5 text-sm font-semibold text-soft">{label}</legend>
      <div className="flex flex-wrap gap-2">
        {[...offered]
          .toSorted((a, b) => a - b)
          .map((minutes) => (
            <label
              key={minutes}
              className="relative flex h-10 cursor-pointer items-center rounded-full bg-hover px-4 font-semibold transition has-checked:bg-ink has-checked:text-panel has-focus-visible:outline-2 has-focus-visible:outline-accent"
            >
              <input
                type="checkbox"
                name={name}
                value={minutes}
                defaultChecked={chosen.includes(minutes)}
                className="sr-only"
              />
              {reminderText(minutes, allDay)}
            </label>
          ))}
      </div>
    </fieldset>
  );
}

export function chosenReminders(values: FormData, name: string): number[] {
  return values.getAll(name).map(Number);
}
