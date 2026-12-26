interface Props {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

export function Toggle({ label, checked, onChange }: Props) {
  return (
    <label className="relative flex h-11 cursor-pointer items-center justify-between gap-3 rounded-xl font-semibold has-focus-visible:outline-2 has-focus-visible:outline-accent">
      {label}
      <input
        type="checkbox"
        checked={checked}
        onChange={({ target }) => onChange(target.checked)}
        className="peer sr-only"
      />
      <span className="h-7 w-12 shrink-0 rounded-full bg-hover p-1 transition-colors peer-checked:bg-accent after:block after:size-5 after:rounded-full after:bg-panel after:shadow after:transition-transform peer-checked:after:translate-x-5" />
    </label>
  );
}
