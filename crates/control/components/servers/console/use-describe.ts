import { useCallback } from "react";
import { useTranslations } from "use-intl";

import type { ConsoleEntry } from "./console-buffer";

/** The text of an entry as the reader sees it: the sentence of a `system` line, the plain text otherwise.
 * Search and downloads use it too, so they match what is shown. */
export function useDescribe() {
  const t = useTranslations("servers.console");
  return useCallback(
    (entry: ConsoleEntry): string => {
      if (entry.kind !== "system" || !entry.event) return entry.plain;
      // The text of an idle stop is its minutes, worded into the sentence.
      if (entry.event === "idle") return t("event.idle", { actor: entry.actor ?? "", minutes: entry.plain });
      if (entry.event === "swap") return t("event.swap", { actor: entry.actor ?? "", server: entry.plain });
      const sentence = t(`event.${entry.event}`, { actor: entry.actor ?? "" });
      return entry.plain ? `${sentence}: ${entry.plain}` : sentence;
    },
    [t],
  );
}
