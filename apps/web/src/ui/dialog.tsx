import { Dialog as Base } from "@base-ui/react/dialog";
import { clsx } from "clsx";
import type { ReactNode } from "react";

import { Modal } from "./modal";

interface Props {
  open: boolean;
  onClose: () => void;
  title: string;
  wide?: boolean;
  children: ReactNode;
}

export function Dialog({ open, onClose, title, wide = false, children }: Props) {
  return (
    <Modal
      open={open}
      onClose={onClose}
      className={clsx(
        "fixed inset-x-0 bottom-0 z-8 mx-auto max-h-[85dvh] w-full rounded-t-[2rem] bg-popup p-7 pb-[max(1.75rem,env(safe-area-inset-bottom))] pointer-fine:px-4 pointer-fine:[scrollbar-gutter:stable_both-edges] shadow-2xl transition-opacity duration-200 ease-out data-ending-style:opacity-0 data-starting-style:opacity-0 fold:inset-y-0 fold:my-auto fold:h-fit fold:rounded-[2rem]",
        wide ? "max-w-md desktop:max-w-4xl" : "max-w-md",
      )}
    >
      <Base.Title className="poster mb-6 text-5xl">{title}</Base.Title>
      {children}
    </Modal>
  );
}
