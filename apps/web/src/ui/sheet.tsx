import { Dialog as Base } from "@base-ui/react/dialog";
import { clsx } from "clsx";
import { X } from "lucide-react";
import type { CSSProperties, ReactNode } from "react";

import { useTexts } from "../texts";
import { Modal } from "./modal";

export const ROUND_BUTTON =
  "grid size-10 place-items-center rounded-full bg-panel/45 transition-colors hover:bg-panel/75";

const COVERING =
  "fixed inset-0 z-8 shadow-2xl transition-transform duration-400 ease-out max-fold:data-ending-style:translate-y-full max-fold:data-starting-style:translate-y-full fold:inset-y-3 fold:right-3 fold:left-auto fold:w-[25rem] fold:rounded-[1.25rem] fold:data-ending-style:translate-x-[calc(100%+2rem)] fold:data-starting-style:translate-x-[calc(100%+2rem)]";
const DOCKED = "my-3 mr-3 h-[calc(100%-1.5rem)] w-[23rem] rounded-[1.25rem]";

interface Props {
  onClose: () => void;
  dock: HTMLElement | undefined;
  title: string;
  actions: ReactNode;
  className: string;
  style: CSSProperties;
  children: ReactNode;
}

export function Sheet({ onClose, dock, title, actions, className, style, children }: Props) {
  const { common } = useTexts();
  return (
    <Modal
      open
      onClose={onClose}
      dock={dock}
      style={style}
      className={clsx(dock === undefined ? COVERING : DOCKED, className)}
    >
      <div className="flex justify-between p-3.5 pt-[max(0.875rem,env(safe-area-inset-top))]">
        <Base.Close aria-label={common.close} className={ROUND_BUTTON}>
          <X size={20} />
        </Base.Close>
        <div className="flex gap-2">{actions}</div>
      </div>
      <div className="px-6 pt-6 pb-10">
        <Base.Title className="poster text-6xl">{title}</Base.Title>
        {children}
      </div>
    </Modal>
  );
}
