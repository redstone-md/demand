import { en, type Messages } from "./en";
import { ru } from "./ru";

const catalogues: Record<string, Messages> = { en, ru };

/** The catalogue of a locale; unknown locales get English. */
export function messagesFor(locale: string): Messages {
  return catalogues[locale] ?? en;
}

/** Display names of the configured locales, in their own language. */
export const localeNames: Record<string, string> = { en: "English", ru: "Русский" };

export type { Messages };
