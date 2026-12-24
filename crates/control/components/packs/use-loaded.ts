import { useEffect, useState } from "react";

import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** The answer for `key`; the one before is dropped as soon as the key changes. Nothing is asked without a key. */
export function useLoaded<T>(key: string | undefined, load: () => Promise<T>) {
  const actionMessage = useActionMessage();
  const [state, setState] = useState<{ key?: string; value?: T; error?: string }>({});
  useEffect(() => {
    if (!key) return;
    let live = true;
    load()
      .then((value) => live && setState({ key, value }))
      .catch((failure) => live && setState({ key, error: actionMessage(failure) }));
    return () => {
      live = false;
    };
  }, [key]);
  return state.key === key ? state : {};
}
