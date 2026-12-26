import { useTexts } from "../texts";
import { Button } from "./button";
import { Dialog } from "./dialog";
import { ErrorText } from "./error-text";
import { type Messages, useAction } from "./use-action";

interface Props {
  open: boolean;
  onClose: () => void;
  title: string;
  text?: string;
  confirm: string;
  messages?: Messages;
  onConfirm: () => Promise<unknown>;
}

export function ConfirmDialog(props: Props) {
  const { open, onClose, title, text, confirm, messages, onConfirm } = props;
  const { common } = useTexts();
  const { run, pending, error } = useAction(messages);
  return (
    <Dialog open={open} onClose={onClose} title={title}>
      {text !== undefined && <p className="-mt-3 mb-5 text-soft">{text}</p>}
      <ErrorText>{error}</ErrorText>
      <div className="mt-2 grid grid-cols-2 gap-3">
        <Button look="quiet" onClick={onClose}>
          {common.cancel}
        </Button>
        <Button
          disabled={pending}
          onClick={() =>
            run(async () => {
              await onConfirm();
              onClose();
            })
          }
        >
          {confirm}
        </Button>
      </div>
    </Dialog>
  );
}
