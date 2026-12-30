import { useEffect, useEffectEvent } from "react";

import { useTexts } from "../texts";
import { ownZone } from "../time/moments";
import { toast } from "../ui/toast";
import { readCalendars } from "../wasm/hytte_wasm";
import { startImporting, useEditor } from "./use-editor";

export function useImport() {
  const { imports } = useTexts();
  return async (files: Iterable<File>) => {
    const texts = await Promise.all(Array.from(files, (file) => file.text().catch(() => "")));
    const imported = readCalendars(texts, ownZone());
    if (imported.events.length === 0) toast({ text: imports.empty });
    else startImporting(imported);
  };
}

export function useFileDrop() {
  const importFiles = useImport();

  const onDrag = useEffectEvent((event: DragEvent) => {
    const { dataTransfer } = event;
    if (dataTransfer?.types.includes("Files") !== true) return;
    event.preventDefault();
    const editing = useEditor.getState().task !== null;
    dataTransfer.dropEffect = editing ? "none" : "copy";
    if (event.type === "drop" && !editing) void importFiles(dataTransfer.files);
  });

  useEffect(() => {
    const listener = (event: DragEvent) => onDrag(event);
    document.addEventListener("dragover", listener);
    document.addEventListener("drop", listener);
    return () => {
      document.removeEventListener("dragover", listener);
      document.removeEventListener("drop", listener);
    };
  }, []);
}
