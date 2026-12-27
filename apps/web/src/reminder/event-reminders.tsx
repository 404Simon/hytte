import { Bell } from "lucide-react";
import { useState } from "react";

import { api } from "../api/client";
import type { Occurrence } from "../calendar/occurrences";
import { change } from "../copy/sync";
import { Row } from "../event/row";
import { fill, useTexts } from "../texts";
import { Button } from "../ui/button";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { Form } from "../ui/form";
import { useAction } from "../ui/use-action";
import { DeviceHint } from "./device-hint";
import { chosenReminders, ReminderField } from "./reminder-field";
import { useReminderText } from "./use-reminder-text";

export function EventReminders({ occurrence: { event, calendar } }: { occurrence: Occurrence }) {
  const { common, reminders: texts } = useTexts();
  const reminderText = useReminderText();
  const { run, pending, error } = useAction();
  const [open, setOpen] = useState(false);
  const allDay = event.schedule.span.kind === "allDay";
  const defaults = calendar.preferences.reminders;
  const chosen = event.reminders ?? (allDay ? defaults.allDay : defaults.timed);
  const params = { path: { id: event.id } };

  async function save(values: FormData) {
    const body = chosenReminders(values, "reminders");
    await change(api.PUT("/events/{id}/reminders", { params, body }));
    setOpen(false);
  }

  async function reset() {
    await change(api.DELETE("/events/{id}/reminders", { params }));
    setOpen(false);
  }

  return (
    <Row icon={<Bell size={20} />}>
      <button
        type="button"
        aria-haspopup="dialog"
        onClick={() => setOpen(true)}
        className="rounded text-left underline decoration-dotted underline-offset-4"
      >
        {chosen.length === 0
          ? texts.none
          : chosen.map((minutes) => reminderText(minutes, allDay)).join("\n")}
      </button>
      <Dialog open={open} onClose={() => setOpen(false)} title={texts.title}>
        <div className="grid gap-4">
          <Form submit={save} label={common.save}>
            <ReminderField label={texts.when} name="reminders" allDay={allDay} chosen={chosen} />
            <DeviceHint />
          </Form>
          {event.reminders != null && (
            <Button look="quiet" disabled={pending} onClick={() => run(reset)} className="h-12">
              {fill(texts.useDefaults, { calendar: calendar.name })}
            </Button>
          )}
          <ErrorText>{error}</ErrorText>
        </div>
      </Dialog>
    </Row>
  );
}
