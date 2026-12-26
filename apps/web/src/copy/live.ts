import { useEffect } from "react";
import { create } from "zustand";

import { trySync } from "./sync";

const RETRY_AFTER = 5000;

export const useConnection = create(() => ({ online: true }));

export function useLiveUpdates() {
  useEffect(() => {
    let source: EventSource | undefined;
    let retry: ReturnType<typeof setTimeout>;
    let stopped = false;

    async function refresh() {
      const online = await trySync();
      if (stopped) return;
      useConnection.setState({ online });
      if (!online || source?.readyState === EventSource.CLOSED) {
        clearTimeout(retry);
        retry = setTimeout(connect, RETRY_AFTER);
      }
    }

    function connect() {
      source?.close();
      source = new EventSource("/api/v1/live");
      for (const event of ["open", "message", "error"]) {
        source.addEventListener(event, () => void refresh());
      }
    }

    connect();
    return () => {
      stopped = true;
      source?.close();
      clearTimeout(retry);
    };
  }, []);
}
