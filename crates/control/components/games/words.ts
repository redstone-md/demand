import type { Words } from "@volt/api";
import { useLocale } from "use-intl";

/** Picks the reader's language of a text the server sends in both. */
export function useWords(): (words: Words) => string {
  const locale = useLocale();
  return (words) => (locale === "ru" ? words.ru : words.en);
}
