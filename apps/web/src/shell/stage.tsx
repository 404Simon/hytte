import { clsx } from "clsx";
import { type PointerEvent, type ReactNode, useRef, useState } from "react";

import { useTexts } from "../texts";
import { useSidebar } from "./use-sidebar";

export function Stage({ children }: { children: ReactNode }) {
  const { sidebar } = useTexts();
  const { open, close } = useSidebar();
  const { distance, dragging, handlers } = useDragLeft(open, close);
  return (
    <div
      data-open={open || undefined}
      style={{ translate: open ? `max(0px, var(--slide) + ${distance}px)` : undefined }}
      className={clsx(
        "group/stage relative h-full max-fold:overflow-clip max-fold:bg-side max-desktop:duration-400 max-desktop:ease-out",
        !dragging && "max-desktop:transition-[translate,border-radius,box-shadow]",
        open && "pointer-events-none max-fold:rounded-4xl max-fold:shadow-2xl",
      )}
    >
      <div
        inert={open}
        className="grid h-full fold:grid-cols-[var(--rail)_1fr] fold:py-2 fold:pr-2 desktop:grid-cols-1 desktop:grid-rows-1"
      >
        {children}
      </div>
      {open && (
        <button
          type="button"
          aria-label={sidebar.close}
          onClick={close}
          className="pointer-events-auto absolute inset-0 z-6 touch-none fold:left-(--rail)"
          {...handlers}
        />
      )}
    </div>
  );
}

interface Drag {
  distance: number;
  phase: "still" | "leftwards" | "rightwards";
}

const STILL: Drag = { distance: 0, phase: "still" };

function useDragLeft(open: boolean, onDragged: () => void) {
  const start = useRef(0);
  const [{ distance, phase }, setDrag] = useState(STILL);
  if (!open && distance !== 0) setDrag(STILL);
  return {
    distance,
    dragging: phase !== "still",
    handlers: {
      onPointerDown: ({ clientX }: PointerEvent) => {
        start.current = clientX;
      },
      onPointerMove: ({ clientX, pointerType }: PointerEvent) => {
        if (pointerType === "mouse") return;
        const next = Math.min(0, clientX - start.current);
        if (next === distance) return;
        setDrag({ distance: next, phase: next < distance ? "leftwards" : "rightwards" });
      },
      onPointerUp: () => {
        if (phase !== "leftwards") return setDrag(STILL);
        setDrag({ distance, phase: "still" });
        onDragged();
      },
      onPointerCancel: () => setDrag(STILL),
    },
  };
}
