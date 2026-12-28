import { useTexts } from "../texts";
import { Column, Page } from "../ui/page";

export function ReturnToAppPage({ link }: { link: string }) {
  const { google: texts } = useTexts();
  return (
    <Page title={texts.title}>
      <Column>
        <p>{texts.allowed}</p>
        <a
          href={link}
          className="grid h-11 place-items-center rounded-full bg-accent px-5 font-bold text-on-accent transition ease-out hover:brightness-105 active:scale-97"
        >
          {texts.openApp}
        </a>
      </Column>
    </Page>
  );
}
