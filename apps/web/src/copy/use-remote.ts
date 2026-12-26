import { useEffect, useState } from "react";

import { useTexts } from "../texts";
import { explain } from "../ui/use-action";
import { useCopy } from "./copy";

interface Answer<T> {
  load: () => Promise<T>;
  data?: T;
  failure?: unknown;
}

export function useRemote<T>(load: () => Promise<T>) {
  const texts = useTexts();
  const [answer, setAnswer] = useState<Answer<T>>({ load });
  useEffect(() => {
    let latest: symbol | undefined;
    async function refresh() {
      const request = Symbol("request");
      latest = request;
      try {
        const data = await load();
        if (request === latest) setAnswer({ load, data });
      } catch (failure) {
        if (request === latest)
          setAnswer((known) => ({ ...(known.load === load && known), load, failure }));
      }
    }
    void refresh();
    const unsubscribe = useCopy.subscribe(() => void refresh());
    return () => {
      latest = undefined;
      unsubscribe();
    };
  }, [load]);
  const { data, failure } = answer.load === load ? answer : {};
  return { data, error: failure === undefined ? undefined : explain(failure, {}, texts) };
}
