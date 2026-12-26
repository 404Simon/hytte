import type { ReactNode } from "react";

interface PersonProps {
  name: string;
  detail: string;
  children: ReactNode;
}

export function Person({ name, detail, children }: PersonProps) {
  return (
    <li className="flex flex-wrap items-center gap-2">
      <div className="min-w-40 flex-1">
        <p className="truncate font-bold">{name}</p>
        <p className="truncate text-sm text-soft">{detail}</p>
      </div>
      <div className="flex flex-wrap items-center gap-2">{children}</div>
    </li>
  );
}
