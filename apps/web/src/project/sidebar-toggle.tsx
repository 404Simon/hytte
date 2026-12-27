import { useTexts } from "../texts";
import { ErrorText } from "../ui/error-text";
import { Toggle } from "../ui/toggle";
import { useAction } from "../ui/use-action";

interface Props<Id> {
  id: Id;
  hidden: Id[];
  onChange: (hidden: Id[]) => Promise<void>;
}

export function SidebarToggle<Id>({ id, hidden, onChange }: Props<Id>) {
  const { sidebar } = useTexts();
  const { run, error } = useAction();
  const others = hidden.filter((other) => other !== id);
  return (
    <div>
      <Toggle
        label={sidebar.shown}
        checked={!hidden.includes(id)}
        onChange={(shown) => run(() => onChange(shown ? others : [...others, id]))}
      />
      <ErrorText>{error}</ErrorText>
    </div>
  );
}
