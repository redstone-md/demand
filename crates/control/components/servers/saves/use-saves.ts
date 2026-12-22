import { listSaves, saveJob, type SaveJob, type SaveList } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";

import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** How often a running change is asked about. */
const POLL_MS = 1000;
/** How often changes others started are looked for. */
const IDLE_POLL_MS = 10_000;

/**
 * The saves of a server and the change that runs on them. The list comes from the machine, so it is read once per
 * visit and again when a change ends, which `onEnded` hears of, or when the server started or stopped. `phase` is what
 * the server does, or `null` while its machine cannot answer.
 */
export function useSaves(serverId: string, phase: string | null, onEnded: (job: SaveJob) => void) {
  const actionMessage = useActionMessage();
  const enabled = phase !== null;
  const settled = phase === "online" || phase === "offline" || phase === "failed" ? phase : "between";
  const [list, setList] = useState<SaveList>();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string>();
  const [job, setJob] = useState<SaveJob | null>(null);
  const known = useRef(job);
  const ended = useRef(onEnded);
  ended.current = onEnded;
  const ticket = useRef(0);

  const follow = useCallback((next: SaveJob | null) => {
    known.current = next;
    setJob(next);
  }, []);

  const refresh = useCallback(async () => {
    const mine = ++ticket.current;
    setLoading(true);
    try {
      const next = await listSaves({ id: serverId });
      if (mine !== ticket.current) return;
      setList(next);
      setError(undefined);
      follow(next.job ?? null);
    } catch (failure) {
      if (mine === ticket.current) setError(actionMessage(failure));
    } finally {
      if (mine === ticket.current) setLoading(false);
    }
  }, [serverId, actionMessage, follow]);

  useEffect(() => {
    if (enabled) void refresh();
  }, [enabled, settled, refresh]);

  const running = job?.state === "running";
  useEffect(() => {
    if (!enabled) return;
    const timer = setInterval(
      async () => {
        const answer = await saveJob({ id: serverId }).catch(() => null);
        const next = answer?.job;
        if (!next) return;
        const before = known.current;
        if (next.id === before?.id && next.state === before.state && next.stage === before.stage) return;
        const over = next.state !== "running" && (next.id !== before?.id || before.state === "running");
        follow(next);
        if (over) {
          ended.current(next);
          void refresh();
        }
      },
      running ? POLL_MS : IDLE_POLL_MS,
    );
    return () => clearInterval(timer);
  }, [enabled, running, serverId, follow, refresh]);

  return { list, loading, error, job, running, refresh, track: follow };
}
