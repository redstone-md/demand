import { readVoice, type VoiceRoom } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";

import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** People come and go, so the room is read again this often while the page is in view. */
const POLL_MS = 5000;

/** The room of a voice server while it runs, and `act`, which runs a change and reads the room again. */
export function useVoice(serverId: string, enabled: boolean) {
  const actionMessage = useActionMessage();
  const [room, setRoom] = useState<VoiceRoom>();
  const [error, setError] = useState<string>();
  const [loading, setLoading] = useState(false);
  const [pending, setPending] = useState(false);
  const ticket = useRef(0);
  const reading = useRef(false);

  const refresh = useCallback(async () => {
    const mine = ++ticket.current;
    setLoading(true);
    reading.current = true;
    try {
      const next = await readVoice({ id: serverId });
      if (mine !== ticket.current) return;
      setRoom(next);
      setError(undefined);
    } catch (failure) {
      if (mine === ticket.current) setError(actionMessage(failure));
    } finally {
      if (mine === ticket.current) {
        setLoading(false);
        reading.current = false;
      }
    }
  }, [serverId, actionMessage]);

  useEffect(() => {
    if (!enabled) return;
    void refresh();
    const timer = setInterval(() => {
      // A slow answer is waited for: another read would take its place each time.
      if (document.visibilityState === "visible" && !reading.current) void refresh();
    }, POLL_MS);
    return () => {
      clearInterval(timer);
      // An answer that is still on its way is about a server that has stopped since.
      ticket.current++;
      reading.current = false;
      setLoading(false);
    };
  }, [enabled, refresh]);

  /** Returns what went wrong, worded for the viewer, or nothing. */
  const act = useCallback(
    async (change: () => Promise<unknown>): Promise<string | undefined> => {
      setPending(true);
      try {
        await change();
        return undefined;
      } catch (failure) {
        return actionMessage(failure);
      } finally {
        await refresh();
        setPending(false);
      }
    },
    [actionMessage, refresh],
  );

  return { room, error, loading, pending, refresh, act };
}

export type Act = ReturnType<typeof useVoice>["act"];
