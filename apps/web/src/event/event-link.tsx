import { Link } from "@tanstack/react-router";
import type { CSSProperties, ReactNode } from "react";

import type { Occurrence } from "../calendar/occurrences";

interface Props {
  occurrence: Occurrence;
  className: string;
  style: CSSProperties;
  children: ReactNode;
}

export function EventLink({ occurrence, ...props }: Props) {
  return <Link to="/" search={(previous) => ({ ...previous, event: occurrence.id })} {...props} />;
}
