import de from "../../../locales/de.json";
import en from "../../../locales/en.json";
import type { Schemas } from "./api/client";
import { useSession } from "./session";

export type Texts = typeof en;
export type Language = Schemas["Language"];

const TEXTS: Record<Language, Texts> = { de, en };

function deviceLanguage(): Language {
  const languages = navigator.languages.map((tag) => tag.slice(0, 2));
  return languages.find((language) => language === "de" || language === "en") ?? "en";
}

export function useLanguage(): Language {
  return useSession((session) => session.user?.language) ?? deviceLanguage();
}

export function useTexts(): Texts {
  return TEXTS[useLanguage()];
}

export function fill(text: string, values: Record<string, string>): string {
  return text.replace(/\{(\w+)\}/g, (placeholder, name: string) => values[name] ?? placeholder);
}
