import { launcherState, type LauncherView } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";

const WORKING_MS = 1500;
const IDLE_MS = 20_000;

/** The launcher tab's state, asked for again more often while files are gathered. */
export function useLauncher(serverId: string, initial: LauncherView) {
  const [view, setView] = useState(initial);
  const ticket = useRef(0);
  const refresh = useCallback(async () => {
    const mine = ++ticket.current;
    const next = await launcherState({ id: serverId }).catch(() => null);
    // An answer from before a change must not undo it.
    if (next && mine === ticket.current) setView(next);
  }, [serverId]);
  const put = useCallback((next: LauncherView) => {
    ticket.current += 1;
    setView(next);
  }, []);

  const working = view.files?.state === "gathering";
  useEffect(() => {
    const timer = setInterval(() => document.visibilityState === "visible" && void refresh(), working ? WORKING_MS : IDLE_MS);
    return () => clearInterval(timer);
  }, [working, refresh]);
  return { view, put, refresh };
}
