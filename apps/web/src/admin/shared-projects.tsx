import { Link } from "@tanstack/react-router";
import { ChevronRight } from "lucide-react";

import { useTexts } from "../texts";
import { ErrorText } from "../ui/error-text";
import { Section } from "../ui/page";
import { ROW } from "../ui/row";
import { useSharedProjects } from "./use-shared-projects";

export function SharedProjects() {
  const { admin: texts } = useTexts();
  const { data: projects, error } = useSharedProjects();
  return (
    <Section title={texts.projects}>
      <ErrorText>{error}</ErrorText>
      {projects?.length === 0 && <p className="text-soft">{texts.noProjects}</p>}
      <div className="grid gap-2">
        {projects?.map(({ id, name }) => (
          <Link key={id} to="/admin/projects/$id" params={{ id }} className={ROW}>
            <span className="truncate">{name}</span>
            <ChevronRight size={18} />
          </Link>
        ))}
      </div>
    </Section>
  );
}
