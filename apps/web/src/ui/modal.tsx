import { Dialog as Base } from "@base-ui/react/dialog";
import { type CSSProperties, type ReactNode, useRef } from "react";

const FIRST = "[data-initial-focus]";

function initialFocusOf(popup: HTMLElement | null) {
  if (popup?.contains(document.activeElement) === true) return false;
  return popup?.querySelector<HTMLElement>(FIRST) ?? popup;
}

interface Props {
  open: boolean;
  onClose: () => void;
  dock?: HTMLElement | undefined;
  className: string;
  style?: CSSProperties;
  children: ReactNode;
}

export function Modal({ open, onClose, dock, className, style, children }: Props) {
  const popup = useRef<HTMLDivElement>(null);
  const docked = dock !== undefined;
  return (
    <Base.Root
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      modal={!docked}
      disablePointerDismissal={docked}
    >
      <Base.Portal container={dock} className={docked ? "h-full" : ""}>
        {!docked && (
          <Base.Backdrop
            forceRender
            className="fixed inset-0 z-8 bg-scrim transition-opacity duration-300 data-ending-style:opacity-0 data-starting-style:opacity-0"
          />
        )}
        <Base.Popup
          ref={popup}
          data-docked={docked || undefined}
          initialFocus={() => initialFocusOf(popup.current)}
          style={style}
          className={`overflow-auto outline-none ${className}`}
        >
          {children}
        </Base.Popup>
      </Base.Portal>
    </Base.Root>
  );
}
