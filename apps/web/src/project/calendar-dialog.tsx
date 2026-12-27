import { useState } from "react";

import { api, required } from "../api/client";
import type { CalendarId } from "../api/schema";
import { type Calendar, type Project, useCopy } from "../copy/copy";
import { arrangeSidebar } from "../copy/sidebar";
import { change } from "../copy/sync";
import { DeviceHint } from "../reminder/device-hint";
import { chosenReminders, ReminderField } from "../reminder/reminder-field";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { ConfirmDialog } from "../ui/confirm-dialog";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { TextLink } from "../ui/text-link";
import { toast } from "../ui/toast";
import { useAction } from "../ui/use-action";
import { ColorField } from "./color-field";
import { SidebarToggle } from "./sidebar-toggle";

interface Props {
  project: Project;
  editing: Calendar | "new" | null;
  onClose: () => void;
}

export function CalendarDialog({ project, editing, onClose }: Props) {
  const { calendars: texts, common, reminders: reminderTexts, subscriptions } = useTexts();
  const { run, pending, error } = useAction();
  const [removing, setRemoving] = useState(false);
  const hidden = useCopy(({ sidebar }) => sidebar.hiddenCalendars);
  const calendar = editing === "new" ? null : editing;
  const manages = project.role !== "viewer";
  const subscribed = calendar?.subscription != null;
  const editable = manages && !subscribed;
  const { color = null, reminders } = calendar?.preferences ?? {};

  function title() {
    if (calendar === null) return texts.create;
    return manages ? fill(texts.edit, { calendar: calendar.name }) : calendar.name;
  }

  async function save(values: FormData) {
    const id = editable ? await saveDetails(values) : calendar?.id;
    if (id === undefined) return;
    const params = { path: { id: project.id, calendar_id: id } };
    const chosen = {
      timed: chosenReminders(values, "timed"),
      allDay: chosenReminders(values, "allDay"),
    };
    await change(
      api.PUT("/projects/{id}/calendars/{calendar_id}/preferences", {
        params,
        body: { color, reminders: chosen },
      }),
    );
    onClose();
  }

  async function saveDetails(values: FormData): Promise<CalendarId> {
    const body = { name: text(values, "name"), color: text(values, "color") };
    if (calendar === null) {
      const params = { path: { id: project.id } };
      return (await required(api.POST("/projects/{id}/calendars", { params, body }))).id;
    }
    const params = { path: { id: project.id, calendar_id: calendar.id } };
    await api.PUT("/projects/{id}/calendars/{calendar_id}", { params, body });
    return calendar.id;
  }

  async function remove(id: CalendarId) {
    const params = { path: { id: project.id, calendar_id: id } };
    await change(api.DELETE("/projects/{id}/calendars/{calendar_id}", { params }));
    onClose();
    return params;
  }

  async function moveToTrash({ id, name }: Calendar) {
    const params = await remove(id);
    toast({
      text: fill(texts.deleted, { calendar: name }),
      undo: () => change(api.POST("/projects/{id}/calendars/{calendar_id}/restore", { params })),
    });
  }

  return (
    <Dialog open={editing !== null} onClose={onClose} title={title()}>
      {subscribed && <p className="mb-5 text-soft">{subscriptions.readOnly}</p>}
      {calendar !== null && (
        <SidebarToggle
          id={calendar.id}
          hidden={hidden}
          onChange={(hiddenCalendars) => arrangeSidebar({ hiddenCalendars })}
        />
      )}
      <Form submit={save} label={common.save}>
        {editable && (
          <>
            <Field label={texts.name} name="name" defaultValue={calendar?.name} required />
            <ColorField label={texts.color} name="color" color={calendar?.color} />
          </>
        )}
        <ReminderField
          label={reminderTexts.timed}
          name="timed"
          allDay={false}
          chosen={reminders?.timed ?? []}
        />
        <ReminderField
          label={reminderTexts.allDay}
          name="allDay"
          allDay
          chosen={reminders?.allDay ?? []}
        />
        <DeviceHint />
      </Form>
      {calendar === null && (
        <p className="mt-3 text-center">
          <TextLink to="/settings">{subscriptions.open}</TextLink>
        </p>
      )}
      {subscribed && project.kind === "personal" && (
        <p className="mt-3 text-center">
          <TextLink to="/settings">{subscriptions.manage}</TextLink>
        </p>
      )}
      {subscribed && manages && project.kind !== "personal" && (
        <>
          <Button
            look="quiet"
            onClick={() => setRemoving(true)}
            className="mt-3 h-12 w-full text-danger"
          >
            {subscriptions.remove}
          </Button>
          <ConfirmDialog
            open={removing}
            onClose={() => setRemoving(false)}
            title={fill(subscriptions.removeTitle, { calendar: calendar.name })}
            text={subscriptions.removeText}
            confirm={subscriptions.remove}
            onConfirm={() => remove(calendar.id)}
          />
        </>
      )}
      {editable && calendar !== null && (
        <Button
          look="quiet"
          disabled={pending}
          onClick={() => run(() => moveToTrash(calendar))}
          className="mt-3 h-12 w-full text-danger"
        >
          {texts.delete}
        </Button>
      )}
      <ErrorText>{error}</ErrorText>
    </Dialog>
  );
}
