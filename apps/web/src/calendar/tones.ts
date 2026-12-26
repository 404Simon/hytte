import type { CSSProperties } from "react";

import type { Calendar } from "../copy/copy";

export function tones({ color, preferences }: Calendar): CSSProperties {
  return { "--calendar": preferences.color ?? color };
}
