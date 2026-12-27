import { api } from "../api/client";
import type { ProjectId } from "../api/schema";
import type { Calendar } from "../copy/copy";
import { change } from "../copy/sync";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { TextLink } from "../ui/text-link";
import { toast } from "../ui/toast";
import { useAction } from "../ui/use-action";
import { ColorField } from "./color-field";

interface Props {
  projectId: ProjectId;
  editing: Calendar | "new" | null;
  onClose: () => void;
}

export function CalendarDialog({ projectId, editing, onClose }: Props) {
  const { calendars: texts, common, subscriptions } = useTexts();
  const { run, pending, error } = useAction();
  const calendar = editing === "new" ? null : editing;

  async function save(values: FormData) {
    const body = { name: text(values, "name"), color: text(values, "color") };
    await change<unknown>(
      calendar === null
        ? api.POST("/projects/{id}/calendars", { params: { path: { id: projectId } }, body })
        : api.PUT("/projects/{id}/calendars/{calendar_id}", {
            params: { path: { id: projectId, calendar_id: calendar.id } },
            body,
          }),
    );
    onClose();
  }

  async function remove({ id, name }: Calendar) {
    const params = { path: { id: projectId, calendar_id: id } };
    await change(api.DELETE("/projects/{id}/calendars/{calendar_id}", { params }));
    onClose();
    toast({
      text: fill(texts.deleted, { calendar: name }),
      undo: () => change(api.POST("/projects/{id}/calendars/{calendar_id}/restore", { params })),
    });
  }

  return (
    <Dialog
      open={editing !== null}
      onClose={onClose}
      title={calendar ? fill(texts.edit, { calendar: calendar.name }) : texts.create}
    >
      {calendar?.subscription == null ? (
        <Form submit={save} label={common.save}>
          <Field label={texts.name} name="name" defaultValue={calendar?.name} required />
          <ColorField label={texts.color} name="color" color={calendar?.color} />
        </Form>
      ) : (
        <p className="mb-5 text-soft">{subscriptions.readOnly}</p>
      )}
      {calendar === null && (
        <p className="mt-3 text-center">
          <TextLink to="/settings">{subscriptions.open}</TextLink>
        </p>
      )}
      {calendar !== null && (
        <Button
          look="quiet"
          disabled={pending}
          onClick={() => run(() => remove(calendar))}
          className="mt-3 h-12 w-full text-danger"
        >
          {texts.delete}
        </Button>
      )}
      <ErrorText>{error}</ErrorText>
    </Dialog>
  );
}
