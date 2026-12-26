import { api } from "../api/client";
import { newEventId } from "../api/event-id";
import type { EventId } from "../api/schema";
import type { Occurrence } from "../calendar/occurrences";
import { change } from "../copy/sync";
import { useTexts } from "../texts";
import { ConfirmDialog } from "../ui/confirm-dialog";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { toast } from "../ui/toast";
import { useAction } from "../ui/use-action";
import { type Scope, scopesOf } from "./scope";
import { ScopeButtons } from "./scope-buttons";

interface Props {
  open: boolean;
  occurrence: Occurrence;
  onClose: () => void;
  onDeleted: () => void;
}

export function DeleteDialog({ open, occurrence, onClose, onDeleted }: Props) {
  const { event: texts } = useTexts();
  const { run, pending, error } = useAction();

  async function remove(scope: Scope) {
    const { send, restore } = deletion(occurrence, scope);
    await change(send());
    onClose();
    onDeleted();
    toast({ text: texts.deleted, undo: () => change(restore()) });
  }

  if (!occurrence.event.schedule.repeat) {
    return (
      <ConfirmDialog
        open={open}
        onClose={onClose}
        title={texts.confirmDelete}
        confirm={texts.delete}
        onConfirm={() => remove("all")}
      />
    );
  }
  return (
    <Dialog open={open} onClose={onClose} title={texts.confirmDelete}>
      <ErrorText>{error}</ErrorText>
      <ScopeButtons
        scopes={scopesOf(occurrence)}
        disabled={pending}
        onChoose={(scope) => run(() => remove(scope))}
      />
    </Dialog>
  );
}

function deletion({ event: { id }, date }: Occurrence, scope: Scope) {
  switch (scope) {
    case "this": {
      const params = { path: { id, date } };
      return {
        send: () => api.DELETE("/events/{id}/occurrences/{date}", { params }),
        restore: () => api.POST("/events/{id}/occurrences/{date}/restore", { params }),
      };
    }
    case "following": {
      const newId = newEventId();
      const params = { path: { id, date }, query: { newId } };
      return {
        send: () => api.DELETE("/events/{id}/following/{date}", { params }),
        restore: () => restoreEvent(newId),
      };
    }
    case "all":
      return {
        send: () => api.DELETE("/events/{id}", { params: { path: { id } } }),
        restore: () => restoreEvent(id),
      };
  }
}

function restoreEvent(id: EventId) {
  return api.POST("/events/{id}/restore", { params: { path: { id } } });
}
