import { Landscape } from "../landscape/landscape";
import { logOut } from "../session";
import { useLanguage, useTexts } from "../texts";
import { useToday } from "../today";
import { Button } from "../ui/button";

export function HomePage() {
  const { account } = useTexts();
  const today = useToday();
  const month = new Intl.DateTimeFormat(useLanguage(), { month: "long" }).format(today);
  return (
    <main className="flex min-h-full flex-col bg-panel">
      <header className="relative h-52 shrink-0">
        <Landscape month={today.getMonth()} className="absolute inset-0" />
        <h1 className="poster absolute bottom-10 left-5 text-7xl sm:text-8xl">{month}</h1>
      </header>
      <Button look="quiet" onClick={() => void logOut()} className="mx-5 self-start">
        {account.logOut}
      </Button>
    </main>
  );
}
