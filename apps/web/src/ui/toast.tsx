import { create } from "zustand";

import { useTexts } from "../texts";
import { explain, useAction } from "./use-action";

const VISIBLE_FOR = 6000;

interface Message {
  text: string;
  undo?: () => Promise<unknown>;
}

const useToast = create<{ message: Message | null }>(() => ({ message: null }));
let timer: ReturnType<typeof setTimeout>;

export function toast(message: Message) {
  clearTimeout(timer);
  useToast.setState({ message });
  timer = setTimeout(() => useToast.setState({ message: null }), VISIBLE_FOR);
}

export function Toaster() {
  const { message } = useToast();
  const texts = useTexts();
  const { run, pending } = useAction();

  async function undo(undone: Message) {
    try {
      await undone.undo?.();
      useToast.setState({ message: null });
    } catch (failure) {
      toast({ text: explain(failure, {}, texts) });
    }
  }

  return (
    <output className="pointer-events-none fixed inset-x-0 bottom-24 z-9 flex justify-center px-4 fold:bottom-6">
      {message !== null && (
        <span className="flex h-12 min-w-0 items-center gap-3 rounded-full bg-ink pr-2 pl-5 font-semibold text-panel shadow-2xl transition duration-300 ease-out starting:translate-y-10 starting:opacity-0">
          <span className="truncate">{message.text}</span>
          {message.undo && (
            <button
              type="button"
              disabled={pending}
              onClick={() => run(() => undo(message))}
              className="pointer-events-auto h-8 rounded-full bg-panel/20 px-3.5 font-bold transition-colors hover:bg-panel/30"
            >
              {texts.common.undo}
            </button>
          )}
        </span>
      )}
    </output>
  );
}
