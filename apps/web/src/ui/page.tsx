import { Link } from "@tanstack/react-router";
import { ArrowLeft } from "lucide-react";
import type { ReactNode } from "react";

import { useTexts } from "../texts";

export function Page({ title, children }: { title: string; children: ReactNode }) {
  const { settings } = useTexts();
  return (
    <main className="@container min-h-full bg-panel">
      <div className="mx-auto max-w-7xl px-6 pt-6 pb-32 fold:pb-16 @2xl:px-10">
        <Link to="/" aria-label={settings.back} className="-ml-2 inline-block rounded-full p-2">
          <ArrowLeft />
        </Link>
        <h1 className="poster mt-4 text-7xl wrap-break-word">{title}</h1>
        <div className="mt-10 grid items-start gap-x-16 gap-y-10 @2xl:grid-cols-2">{children}</div>
      </div>
    </main>
  );
}

export function Column({ children }: { children: ReactNode }) {
  return <div className="grid min-w-0 grid-cols-1 gap-10">{children}</div>;
}

interface SectionProps {
  title: string;
  action?: ReactNode;
  children: ReactNode;
}

export function Section({ title, action, children }: SectionProps) {
  return (
    <section aria-label={title}>
      <div className="mb-4 flex items-center justify-between">
        <h2 className="poster text-4xl">{title}</h2>
        {action}
      </div>
      {children}
    </section>
  );
}
