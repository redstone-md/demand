import { readUsage, type UsagePoint, type UsageView } from "@volt/api";
import { useEffect, useState } from "react";

/** The agent measures a server every three seconds. */
const POLL_MS = 3000;
/** The wait after a failed poll. */
const RETRY_MS = 10_000;
/** Ten minutes of points; the panel keeps as many. */
const KEPT = 200;

const EMPTY: UsageView = { points: [], reset: true, outdated: false };

/** What the server uses, renewed while the tab is visible and `active`; `null` until the first answer. */
export function useUsage(serverId: string, active: boolean): UsageView | null {
  const [usage, setUsage] = useState<UsageView | null>(null);
  useEffect(() => {
    if (!active) {
      setUsage(null);
      return;
    }
    let timer: ReturnType<typeof setTimeout> | undefined;
    let stopped = false;
    let points: UsagePoint[] = [];
    const poll = async () => {
      let wait = POLL_MS;
      if (document.visibilityState === "visible") {
        try {
          const view = await readUsage({ id: serverId, after: points.at(-1)?.at });
          if (stopped) return;
          points = view.reset ? view.points : [...points, ...view.points].slice(-KEPT);
          setUsage({ ...view, points });
        } catch {
          if (stopped) return;
          // Old figures would read as current ones.
          points = [];
          setUsage((last) => (last?.outdated ? last : EMPTY));
          wait = RETRY_MS;
        }
      }
      timer = setTimeout(poll, wait);
    };
    void poll();
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  }, [serverId, active]);
  return usage;
}
