import type { Schemas } from "../api/client";
import { fill, useTexts } from "../texts";
import { useFormat } from "../time/format";
import { patternOf } from "../wasm/hytte_wasm";

export function useRepeatText(): (repeat: Schemas["Repeat"]) => string {
  const { repeat: texts } = useTexts();
  const { longDate } = useFormat();
  return ({ rule, end }) => {
    const { unit, interval } = patternOf(rule);
    const pattern =
      interval === 1 ? texts.every[unit] : fill(texts.everyFew[unit], { count: String(interval) });
    switch (end.kind) {
      case "never":
        return pattern;
      case "until":
        return `${pattern} ${fill(texts.until, { day: longDate(end.date) })}`;
      case "count":
        return `${pattern}, ${fill(texts.times, { count: String(end.count) })}`;
    }
  };
}
