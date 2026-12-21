import { listPlugins, type InstalledView } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";


/** The server's installed jars, loaded by an action so page reloads do not hash them again. */
export function useInstalled(serverId: string, enabled: boolean) {
  const actionMessage = useActionMessage();
  const [view, setView] = useState<InstalledView>();
  const [error, setError] = useState<string>();
  const [loading, setLoading] = useState(enabled);
  const latest = useRef(0);

  const refresh = useCallback(async () => {
    const ticket = ++latest.current;
    setLoading(true);
    try {
      const next = await listPlugins({ id: serverId });
      if (ticket === latest.current) {
        setView(next);
        setError(undefined);
      }
    } catch (failure) {
      if (ticket === latest.current) setError(actionMessage(failure));
    } finally {
      if (ticket === latest.current) setLoading(false);
    }
  }, [serverId]);

  useEffect(() => {
    if (enabled) void refresh();
  }, [enabled, refresh]);

  return { view, error, loading, refresh };
}
