import { useCallback } from "react";

import { useServerText } from "@/lib/i18n/server-text";

/** Returns a function that words a failed action in the page's language: the first field error, else the error's text. */
export function useActionMessage(): (error: unknown, field?: string) => string | undefined {
  const serverText = useServerText();
  return useCallback(
    (error, field) => {
      if (!(error instanceof Error)) return undefined;
      const fields = (error as Error & { fieldErrors?: Record<string, string[]> }).fieldErrors;
      return serverText((field && fields?.[field]?.[0]) || Object.values(fields ?? {})[0]?.[0] || error.message);
    },
    [serverText],
  );
}
