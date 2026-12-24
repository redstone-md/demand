import { powerServer, type ServerView } from "@volt/api";
import { useEffect, useState } from "react";

import { runLabel } from "@/components/servers/run-badge";

/** Restarts a running server; Demand stops it and starts it again by itself, whether the page stays open or not. */
export function useRestart(server: Pick<ServerView, "id" | "machineId" | "run">) {
  const [restarting, setRestarting] = useState(false);
  const label = runLabel(server);
  useEffect(() => {
    // From here on the page's own badge tells how the start goes.
    if (label === "starting" || label === "waking" || label === "failed") setRestarting(false);
  }, [label]);
  const running = label === "online" || label === "starting";
  const restart = async () => {
    try {
      await powerServer({ id: server.id, action: running ? "restart" : "start" });
      setRestarting(running);
    } catch {
      setRestarting(false);
    }
  };
  return { restarting, restart, running };
}
