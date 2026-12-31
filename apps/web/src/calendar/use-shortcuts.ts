import { startCreating } from "../event/use-editor";
import { togglePanel } from "../shell/panels";
import { useKeys } from "../ui/use-keys";
import { useCalendar } from "./use-calendar";

export function useShortcuts() {
  const { day, today, step, show, switchTo } = useCalendar();
  useKeys({
    ArrowLeft: () => step(-1),
    ArrowRight: () => step(1),
    n: () => startCreating(day),
    t: () => show(today),
    m: () => switchTo("month"),
    w: () => switchTo("week"),
    a: () => switchTo("agenda"),
    d: () => togglePanel("agenda"),
  });
}
