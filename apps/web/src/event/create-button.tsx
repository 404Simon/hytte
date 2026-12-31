import { Plus } from "lucide-react";

import { useCalendar } from "../calendar/use-calendar";
import { useTexts } from "../texts";
import { startCreating } from "./use-editor";

interface Props {
  className: string;
  label?: boolean;
}

export function CreateButton({ className, label = false }: Props) {
  const { editor } = useTexts();
  const { day } = useCalendar();
  return (
    <button
      type="button"
      aria-label={editor.create}
      onClick={() => startCreating(day)}
      className={`bg-accent text-on-accent transition ease-out hover:brightness-105 active:scale-95 ${className}`}
    >
      <Plus size={22} />
      {label && <span>{editor.create}</span>}
    </button>
  );
}
