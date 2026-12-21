import { useState } from "react";

import { useServerText } from "@/lib/i18n/server-text";

/**
 * For small button forms: what the last one was refused for, shown beside the buttons. Without it a refusal,
 * such as a cloud with no free machine, replaces the whole page with the error page.
 */
export function useFormError() {
  const text = useServerText();
  const [message, setMessage] = useState<string | null>(null);
  return {
    handlers: {
      onSubmit: () => setMessage(null),
      onError: (error: unknown) => setMessage(error instanceof Error ? error.message : String(error)),
    },
    alert: message && (
      <p role="alert" className="basis-full text-sm break-words text-danger">
        {text(message)}
      </p>
    ),
  };
}
