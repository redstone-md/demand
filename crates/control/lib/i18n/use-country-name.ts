import { useMemo, useSyncExternalStore } from "react";
import { useLocale } from "use-intl";

const never = () => () => {};

/** Names countries by their ISO code in the reader's language; the code itself until the page runs in the browser, as the server cannot name them. */
export function useCountryName(): (code: string) => string {
  const locale = useLocale();
  const inBrowser = useSyncExternalStore(never, () => true, () => false);
  return useMemo(() => {
    if (!inBrowser) return (code) => code;
    const names = new Intl.DisplayNames(locale, { type: "region" });
    return (code) => names.of(code) ?? code;
  }, [inBrowser, locale]);
}
