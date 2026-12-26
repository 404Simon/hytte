const COLORS = [
  "#e0567a",
  "#d9483b",
  "#e08a2a",
  "#c9a21c",
  "#7fa62b",
  "#2f9e5c",
  "#22a7b0",
  "#3b82d6",
  "#6a63d9",
  "#a45bd6",
];

interface Props {
  label: string;
  name: string;
  color: string | undefined;
}

export function ColorField({ label, name, color }: Props) {
  const colors = color === undefined || COLORS.includes(color) ? COLORS : [color, ...COLORS];
  return (
    <fieldset>
      <legend className="mb-1.5 text-sm font-semibold text-soft">{label}</legend>
      <div className="flex flex-wrap gap-2">
        {colors.map((option) => (
          <input
            key={option}
            type="radio"
            name={name}
            value={option}
            aria-label={option}
            defaultChecked={option === (color ?? COLORS[7])}
            style={{ "--calendar": option }}
            className="calendar-color size-10 cursor-pointer appearance-none rounded-2xl bg-(--bar) transition checked:scale-88 checked:outline-3 checked:outline-offset-3 checked:outline-(--bar)"
          />
        ))}
      </div>
    </fieldset>
  );
}
