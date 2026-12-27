import type { ReactNode } from "react";

export function Row({ icon, children }: { icon: ReactNode; children: ReactNode }) {
  return (
    <li className="flex gap-3.5 whitespace-pre-line">
      <span className="mt-0.5 text-soft">{icon}</span>
      <div className="min-w-0 wrap-break-word">{children}</div>
    </li>
  );
}
