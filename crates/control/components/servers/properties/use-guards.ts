import { powerServer, type ServerView } from "@volt/api";
import { useEffect, useState } from "react";

import { runLabel } from "@/components/servers/run-badge";

/** Asks before the page is closed, reloaded or left through a link while `active`. */
export function useLeaveGuard(active: boolean, message: string) {
  useEffect(() => {
    if (!active) return;
    const unload = (event: BeforeUnloadEvent) => {
      event.preventDefault();
      event.returnValue = "";
    };
    // Capture runs before the client router's own click handler, so a refusal stops the navigation.
    const click = (event: MouseEvent) => {
      if (event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      const link = (event.target as Element | null)?.closest?.("a[href]") as HTMLAnchorElement | null;
      if (!link || link.target === "_blank") return;
      const url = new URL(link.href, location.href);
      if (url.origin === location.origin && url.pathname === location.pathname) return;
      if (!window.confirm(message)) {
        event.preventDefault();
        event.stopPropagation();
      }
    };
    window.addEventListener("beforeunload", unload);
    document.addEventListener("click", click, true);
    return () => {
      window.removeEventListener("beforeunload", unload);
      document.removeEventListener("click", click, true);
    };
  }, [active, message]);
}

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
