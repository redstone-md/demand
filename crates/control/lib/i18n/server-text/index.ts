import { useCallback } from "react";
import { useTranslations } from "use-intl";

import { errorsEn } from "@/lib/i18n/messages/errors/en";
import { matchMessage } from "@/lib/i18n/server-text/match";

type Key = keyof typeof errorsEn.server;

/**
 * Rust actions and loaders answer in English. This returns a function that shows a message Rust sent in the page's
 * language when `errors.server` knows it, and as sent otherwise.
 */
export function useServerText(): (message: string) => string {
  const t = useTranslations("errors.server");
  return useCallback(
    (message) => {
      const found = matchMessage(message, errorsEn.server);
      return found ? t(found.key as Key, found.values as never) : message;
    },
    [t],
  );
}
