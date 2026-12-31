import { api } from "../api/client";
import { change } from "../copy/sync";
import { ColorField } from "../project/color-field";
import { fill, useTexts } from "../texts";
import { ownZone } from "../time/moments";
import { Dialog } from "../ui/dialog";
import { Field } from "../ui/field";
import { Form, text } from "../ui/form";
import { toast } from "../ui/toast";

export function SubscribeDialog({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { calendars, subscriptions: texts } = useTexts();

  async function subscribe(values: FormData) {
    const name = text(values, "name");
    const body = {
      name,
      color: text(values, "color"),
      address: text(values, "address"),
      zone: ownZone(),
    };
    await change(api.POST("/subscriptions", { body }));
    onClose();
    toast({ text: fill(texts.created, { calendar: name }) });
  }

  return (
    <Dialog open={open} onClose={onClose} title={texts.create}>
      <Form
        submit={subscribe}
        messages={{ 413: texts.tooLarge, 422: texts.notACalendar, 502: texts.unreachable }}
        label={texts.subscribe}
      >
        <Field
          label={texts.address}
          hint={texts.addressHint}
          name="address"
          inputMode="url"
          autoComplete="off"
          required
        />
        <Field label={calendars.name} name="name" required />
        <ColorField label={calendars.color} name="color" color={undefined} />
      </Form>
    </Dialog>
  );
}
