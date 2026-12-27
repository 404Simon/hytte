import { type Project, useCopy } from "../copy/copy";
import { arrangeSidebar } from "../copy/sidebar";
import { useTexts } from "../texts";
import { Section } from "../ui/page";
import { SidebarToggle } from "./sidebar-toggle";

export function ProjectVisibility({ id }: Pick<Project, "id">) {
  const { projects: texts } = useTexts();
  const hidden = useCopy(({ sidebar }) => sidebar.hiddenProjects);
  return (
    <Section title={texts.onlyForYou}>
      <SidebarToggle
        id={id}
        hidden={hidden}
        onChange={(hiddenProjects) => arrangeSidebar({ hiddenProjects })}
      />
    </Section>
  );
}
