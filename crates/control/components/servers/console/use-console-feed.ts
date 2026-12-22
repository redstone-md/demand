import { readConsole, type PlayersView, type ServerRun } from "@volt/api";
import { useEffect, useRef, useState } from "react";

import { ConsoleBuffer } from "./console-buffer";

/** How often the console asks for new lines while the tab is visible. */
const POLL_MS = 1000;
/** Waits after failed polls, in order; the last one repeats. */
const BACKOFF_MS = [1000, 2000, 5000, 10000];

/** What the console knows about the server besides its lines. */
export interface FeedState {
  /** Whether the machine is connected. */
  online: boolean;
  /** The last poll failed; polls go on with a growing wait. */
  reconnecting: boolean;
  run: ServerRun | null | undefined;
  /** Unix milliseconds since the server has been online. */
  onlineSince?: number | null;
  /** Unix milliseconds of the machine's last report. */
  contactAt?: number | null;
  /** The agent's player count; `null` while unknown. */
  players?: PlayersView | null;
}

const sameRun = (a: ServerRun | null | undefined, b: ServerRun | null | undefined) =>
  a?.phase === b?.phase && a?.detail === b?.detail;

const samePlayers = (a: PlayersView | null | undefined, b: PlayersView | null | undefined) =>
  JSON.stringify(a ?? null) === JSON.stringify(b ?? null);

/** Where a feed stopped, so one that comes back into sight goes on from there. */
interface Cursor {
  session: number;
  next: number;
}

/** Polls a server's console once a second into a buffer of its own; `serverId` must not change while mounted. */
export function useConsoleFeed(serverId: string, initialRun: ServerRun | null | undefined) {
  const [buffer] = useState(() => new ConsoleBuffer());
  const cursorRef = useRef<Cursor | null>(null);
  const [state, setState] = useState<FeedState>({ online: true, reconnecting: false, run: initialRun });

  useEffect(() => {
    let failures = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let stopped = false;
    const poll = async () => {
      if (document.visibilityState === "visible") {
        try {
          const cursor = cursorRef.current;
          const view = await readConsole({ id: serverId, session: cursor?.session, next: cursor?.next });
          if (stopped) return;
          cursorRef.current = { session: view.session, next: view.next };
          failures = 0;
          if (view.reset) buffer.replace(view.lines);
          else buffer.append(view.lines);
          setState((shown) => {
            const next: FeedState = {
              online: view.online,
              reconnecting: false,
              run: sameRun(shown.run, view.run) ? shown.run : view.run,
              onlineSince: view.onlineSince,
              contactAt: view.contactAt,
              players: samePlayers(shown.players, view.players) ? shown.players : view.players,
            };
            const same = (Object.keys(next) as (keyof FeedState)[]).every((key) => next[key] === shown[key]);
            return same ? shown : next;
          });
        } catch {
          if (stopped) return;
          // The next answer replaces the buffer, so lines missed meanwhile are not stitched in wrongly.
          cursorRef.current = null;
          failures++;
          setState((shown) => (shown.reconnecting ? shown : { ...shown, reconnecting: true }));
        }
      }
      const wait = failures === 0 ? POLL_MS : BACKOFF_MS[Math.min(failures, BACKOFF_MS.length) - 1];
      if (!stopped) timer = setTimeout(poll, wait);
    };
    void poll();
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  }, [serverId, buffer]);

  return { buffer, ...state };
}
