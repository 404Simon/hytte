import { Link } from "@tanstack/react-router";
import { UserRound } from "lucide-react";

import { Landscape } from "../landscape/landscape";
import { useLanguage, useTexts } from "../texts";
import { useToday } from "../today";

export function HomePage() {
  const { settings } = useTexts();
  const today = useToday();
  const month = new Intl.DateTimeFormat(useLanguage(), { month: "long" }).format(today);
  return (
    <main className="flex min-h-full flex-col bg-panel">
      <header className="relative h-52 shrink-0">
        <Landscape month={today.getMonth()} className="absolute inset-0" />
        <h1 className="poster absolute bottom-10 left-5 text-7xl fold:text-8xl">{month}</h1>
        <Link
          to="/settings"
          aria-label={settings.title}
          className="absolute top-4 right-4 desktop:hidden rounded-full bg-panel/70 p-2.5"
        >
          <UserRound size={22} />
        </Link>
      </header>
    </main>
  );
}
