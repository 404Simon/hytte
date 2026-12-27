import { type Project, useCopy } from "../copy/copy";
import { arrangeSidebar } from "../copy/sidebar";
import { useTexts } from "../texts";
import { ErrorText } from "../ui/error-text";
import { Section } from "../ui/page";
import { Toggle } from "../ui/toggle";
import { useAction } from "../ui/use-action";

export function ProjectVisibility({ id }: Pick<Project, "id">) {
  const { projects: texts } = useTexts();
  const hidden = useCopy(({ sidebar }) => sidebar.hiddenProjects);
  const { run, error } = useAction();

  function setShown(shown: boolean) {
    const others = hidden.filter((other) => other !== id);
    return arrangeSidebar({ hiddenProjects: shown ? others : [...others, id] });
  }

  return (
    <Section title={texts.onlyForYou}>
      <Toggle
        label={texts.shown}
        checked={!hidden.includes(id)}
        onChange={(shown) => run(() => setShown(shown))}
      />
      <ErrorText>{error}</ErrorText>
    </Section>
  );
}
