import { powerServer, type ServerView } from "@volt/api";
import { useEffect, useState } from "react";

import { runLabel } from "@/components/servers/run-badge";

/** Stop, then start once the agent reports the server stopped. The page reloads its data every few seconds
 * while the server stops, which is what moves this along; leaving the page leaves the server stopped. */
export function useRestart(server: Pick<ServerView, "id" | "machineId" | "run">) {
  const [restarting, setRestarting] = useState(false);
  const label = runLabel(server);
  useEffect(() => {
    if (!restarting || (label !== "offline" && label !== "failed")) return;
    setRestarting(false);
    void powerServer({ id: server.id, action: "start" }).catch(() => undefined);
  }, [restarting, label, server.id]);
  const running = label === "online" || label === "starting";
  const restart = async () => {
    // A server that already stopped only needs a start; waiting for a stop it never reports would start it twice.
    if (!running) {
      await powerServer({ id: server.id, action: "start" }).catch(() => undefined);
      return;
    }
    try {
      await powerServer({ id: server.id, action: "stop" });
      setRestarting(true);
    } catch {
      setRestarting(false);
    }
  };
  return { restarting, restart, running };
}
