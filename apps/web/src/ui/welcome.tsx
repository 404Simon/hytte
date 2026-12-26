import type { ReactNode } from "react";

import { Landscape } from "../landscape/landscape";
import { useToday } from "../time/clock";
import { monthOf } from "../time/days";
import { Logo } from "./logo";

export function Welcome({ title, children }: { title: string; children: ReactNode }) {
  return (
    <main className="flex min-h-full flex-col bg-panel">
      <div className="relative h-[36vh] min-h-52 shrink-0">
        <Landscape month={monthOf(useToday())} className="absolute inset-0" />
        <div className="absolute top-5 left-5">
          <Logo />
        </div>
      </div>
      <div className="mx-auto w-full max-w-sm px-6 pt-4 pb-12">
        <h1 className="poster mb-7 text-7xl">{title}</h1>
        {children}
      </div>
    </main>
  );
}
