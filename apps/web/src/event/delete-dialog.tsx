import { api } from "../api/client";
import { newEventId } from "../api/event-id";
import type { EventId } from "../api/schema";
import type { Occurrence } from "../calendar/occurrences";
import { change } from "../copy/sync";
import { useTexts } from "../texts";
import { Button } from "../ui/button";
import { Dialog } from "../ui/dialog";
import { ErrorText } from "../ui/error-text";
import { toast } from "../ui/toast";
import { useAction } from "../ui/use-action";
import type { Scope } from "./scope";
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

  function remove(scope: Scope) {
    run(async () => {
      const { send, restore } = deletion(occurrence, scope);
      await change(send());
      onClose();
      onDeleted();
      toast({ text: texts.deleted, undo: () => change(restore()) });
    });
  }

  return (
    <Dialog open={open} onClose={onClose} title={texts.confirmDelete}>
      <ErrorText>{error}</ErrorText>
      {occurrence.event.schedule.repeat ? (
        <ScopeButtons occurrence={occurrence} disabled={pending} onChoose={remove} />
      ) : (
        <div className="grid grid-cols-2 gap-3">
          <Button look="quiet" onClick={onClose}>
            {texts.keep}
          </Button>
          <Button disabled={pending} onClick={() => remove("all")}>
            {texts.delete}
          </Button>
        </div>
      )}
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
