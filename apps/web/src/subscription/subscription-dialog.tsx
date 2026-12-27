import { useState } from "react";

import { api, type Schemas } from "../api/client";
import type { ProjectId } from "../api/schema";
import { change } from "../copy/sync";
import { ColorField } from "../project/color-field";
import { useProjectName } from "../project/use-project-name";
import { useSortedProjects } from "../project/use-sorted-projects";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { ConfirmDialog } from "../ui/confirm-dialog";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { Select } from "../ui/select";
import { useAction } from "../ui/use-action";

type Subscription = Schemas["Subscription"];
type Shown = Schemas["Access"] | "none";

interface Props {
  subscription: Subscription | undefined;
  onClose: () => void;
}

export function SubscriptionDialog({ subscription, onClose }: Props) {
  return (
    <Dialog open={subscription !== undefined} onClose={onClose} title={subscription?.name ?? ""}>
      {subscription && <Settings subscription={subscription} onClose={onClose} />}
    </Dialog>
  );
}

function Settings({ subscription, onClose }: { subscription: Subscription; onClose: () => void }) {
  const { calendars, common, subscriptions: texts } = useTexts();
  const [deleting, setDeleting] = useState(false);
  const { id, name, color } = subscription;
  const params = { path: { id } };

  async function save(values: FormData) {
    const body = { name: text(values, "name"), color: text(values, "color") };
    await change(api.PUT("/subscriptions/{id}", { params, body }));
    onClose();
  }

  return (
    <div className="grid gap-7">
      <Projects subscription={subscription} />
      <Form submit={save} label={common.save}>
        <Field label={calendars.name} name="name" defaultValue={name} required />
        <ColorField label={calendars.color} name="color" color={color} />
      </Form>
      <Button look="quiet" onClick={() => setDeleting(true)} className="-mt-4 h-12">
        {texts.delete}
      </Button>
      <ConfirmDialog
        open={deleting}
        onClose={() => setDeleting(false)}
        title={fill(texts.deleteTitle, { calendar: name })}
        text={texts.deleteText}
        confirm={texts.delete}
        onConfirm={() => change(api.DELETE("/subscriptions/{id}", { params }))}
      />
    </div>
  );
}

function Projects({ subscription: { id, links, source } }: { subscription: Subscription }) {
  const { subscriptions: texts } = useTexts();
  const { run, error } = useAction();
  const projectName = useProjectName();
  const { edit, ...reading } = texts.access;
  const options: Partial<Record<Shown, string>> =
    source.kind === "google" && source.editable ? { ...reading, edit } : reading;
  const accessTo = new Map(links.map(({ projectId, access }) => [projectId, access]));
  const projects = useSortedProjects().filter(
    (project) => project.role !== "viewer" || accessTo.has(project.id),
  );

  function show(projectId: ProjectId, access: Shown) {
    const params = { path: { id, project_id: projectId } };
    return change<unknown>(
      access === "none"
        ? api.DELETE("/subscriptions/{id}/projects/{project_id}", { params })
        : api.PUT("/subscriptions/{id}/projects/{project_id}", { params, body: { access } }),
    );
  }

  return (
    <section aria-label={texts.projects} className="grid gap-4">
      <p className="text-soft">{texts.accessHint}</p>
      {projects.map((project) => (
        <div key={project.id} className="flex items-center justify-between gap-4">
          <span className="truncate font-semibold">{projectName(project)}</span>
          <Select
            label={projectName(project)}
            options={options}
            value={accessTo.get(project.id) ?? "none"}
            onChoose={(access) => run(() => show(project.id, access))}
          />
        </div>
      ))}
      <ErrorText>{error}</ErrorText>
    </section>
  );
}
