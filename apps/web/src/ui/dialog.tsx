import { Dialog as Base } from "@base-ui/react/dialog";
import type { ReactNode } from "react";

import { Modal } from "./modal";

interface Props {
  open: boolean;
  onClose: () => void;
  title: string;
  children: ReactNode;
}

export function Dialog({ open, onClose, title, children }: Props) {
  return (
    <Modal
      open={open}
      onClose={onClose}
      className="fixed inset-x-0 bottom-0 z-8 mx-auto max-h-[85dvh] w-full max-w-md rounded-t-[2rem] bg-popup p-7 pb-[max(1.75rem,env(safe-area-inset-bottom))] shadow-2xl transition duration-300 ease-out data-ending-style:translate-y-8 data-ending-style:opacity-0 data-starting-style:translate-y-8 data-starting-style:opacity-0 fold:inset-y-0 fold:my-auto fold:h-fit fold:rounded-[2rem]"
    >
      <Base.Title className="poster mb-6 text-5xl">{title}</Base.Title>
      {children}
    </Modal>
  );
}
