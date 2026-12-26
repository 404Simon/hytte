import type { Schemas } from "../api/client";
import type { ProjectId } from "../api/schema";
import { useMembers } from "../project/members";
import { useTexts } from "../texts";
import { Choice } from "../ui/choice";
import { ErrorText } from "../ui/error-text";
import { Toggle } from "../ui/toggle";

type Audience = Schemas["Audience"];

interface Props {
  projectId: ProjectId;
  value: Audience;
  onChange: (audience: Audience) => void;
}

export function AudienceFields({ projectId, value, onChange }: Props) {
  const { editor } = useTexts();
  const { data: members = [], error } = useMembers(projectId);
  if (error !== undefined) return <ErrorText>{error}</ErrorText>;
  if (members.length < 2) return null;
  const everyone = members.map(({ id }) => id);
  const chosen = value.kind === "chosen" ? value.members : [];
  return (
    <div>
      <Choice
        label={editor.audience}
        options={editor.audiences}
        value={value.kind}
        onChange={(kind) => onChange(kind === "everyone" ? { kind } : { kind, members: everyone })}
      />
      {value.kind === "chosen" && (
        <div className="mt-2">
          {members.map(({ id, name }) => (
            <Toggle
              key={id}
              label={name}
              checked={chosen.includes(id)}
              onChange={(invited) =>
                onChange({
                  kind: "chosen",
                  members: invited ? [...chosen, id] : chosen.filter((other) => other !== id),
                })
              }
            />
          ))}
        </div>
      )}
    </div>
  );
}
