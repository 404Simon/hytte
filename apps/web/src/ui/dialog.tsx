import { Dialog as Base } from "@base-ui/react/dialog";
import { type ReactNode, useRef } from "react";

interface Props {
  open: boolean;
  onClose: () => void;
  title: string;
  children: ReactNode;
}

export function Dialog({ open, onClose, title, children }: Props) {
  const popup = useRef<HTMLDivElement>(null);
  return (
    <Base.Root open={open} onOpenChange={(next) => !next && onClose()}>
      <Base.Portal>
        <Base.Backdrop className="fixed inset-0 z-8 bg-scrim transition-opacity duration-300 data-ending-style:opacity-0 data-starting-style:opacity-0" />
        <Base.Viewport className="fixed inset-0 z-8 flex items-end justify-center fold:items-center fold:p-6">
          <Base.Popup
            ref={popup}
            initialFocus={popup}
            className="w-full max-w-md rounded-t-[2rem] bg-popup p-7 max-h-[85dvh] overflow-auto pb-[max(1.75rem,env(safe-area-inset-bottom))] shadow-2xl outline-none transition duration-300 ease-out data-ending-style:translate-y-8 data-ending-style:opacity-0 data-starting-style:translate-y-8 data-starting-style:opacity-0 fold:rounded-[2rem]"
          >
            <Base.Title className="poster mb-6 text-5xl">{title}</Base.Title>
            {children}
          </Base.Popup>
        </Base.Viewport>
      </Base.Portal>
    </Base.Root>
  );
}
