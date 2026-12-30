import { powerServer, type ServerView } from "@volt/api";
import { useEffect, useState } from "react";

import { runLabel } from "@/components/servers/run-badge";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** Restarts a running server; Demand stops it and starts it again by itself, whether the page stays open or not. */
export function useRestart(server: Pick<ServerView, "id" | "machineId" | "run">) {
  const actionMessage = useActionMessage();
  const [restarting, setRestarting] = useState(false);
  const [error, setError] = useState<string>();
  const label = runLabel(server);
  useEffect(() => {
    // From here on the page's own badge tells how the start goes.
    if (label === "starting" || label === "waking" || label === "failed") setRestarting(false);
  }, [label]);
  const running = label === "online" || label === "starting";
  const restart = async () => {
    setError(undefined);
    try {
      await powerServer({ id: server.id, action: running ? "restart" : "start" });
      setRestarting(running);
    } catch (failure) {
      setError(actionMessage(failure));
      setRestarting(false);
    }
  };
  return { restarting, restart, running, error };
}
