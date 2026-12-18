import { readConsole, sendConsole, type ServerView } from "@volt/api";
import { useEffect, useState } from "react";
import { useTranslations } from "use-intl";
import { useAction } from "volt-rs/actions";

import { ConsolePanel } from "@/components/servers/console-panel";
import { runLabel } from "@/components/servers/run-badge";

/** How often the console asks for new lines while the tab is visible. */
const POLL_MS = 1000;
/** Lines kept in the browser; the control plane keeps 500 per server. */
const KEPT = 1000;

interface Cursor {
  session: number;
  next: number;
}

/** A server's console, polled for new lines, with a command field while the server runs. */
export function LiveConsole({ server }: { server: ServerView }) {
  const t = useTranslations("servers.console");
  const [lines, setLines] = useState<string[]>([]);
  const [online, setOnline] = useState(true);
  const [run, setRun] = useState(server.run);
  const send = useAction(sendConsole);

  useEffect(() => {
    let cursor: Cursor | null = null;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let stopped = false;
    const poll = async () => {
      if (document.visibilityState === "visible") {
        try {
          const view = await readConsole({ id: server.id, session: cursor?.session, next: cursor?.next });
          if (stopped) return;
          cursor = { session: view.session, next: view.next };
          setOnline(view.online);
          setRun((shown) => (shown?.phase === view.run?.phase && shown?.detail === view.run?.detail ? shown : view.run));
          // An idle console keeps its array, so a thousand lines are not rendered again every second.
          if (view.reset || view.lines.length > 0) {
            setLines((shown) => (view.reset ? view.lines : [...shown, ...view.lines]).slice(-KEPT));
          }
        } catch {
          // A failed poll is retried on the next tick.
        }
      }
      if (!stopped) timer = setTimeout(poll, POLL_MS);
    };
    void poll();
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  }, [server.id]);

  const label = runLabel({ ...server, run });
  const running = label === "online";
  const hint = !server.machineId
    ? t("noMachine")
    : !online
      ? t("offline")
      : label === "starting"
        ? t("starting")
        : t("stopped");
  const error = send.error instanceof Error ? (send.fieldErrors?.command?.[0] ?? send.error.message) : undefined;

  return (
    <ConsolePanel
      label={t("label")}
      lines={lines}
      empty={online ? t("empty") : hint}
      prompt={running ? { label: t("command"), placeholder: t("placeholder"), send: t("send") } : null}
      hint={hint}
      error={error}
      pending={send.pending}
      followLabel={t("follow")}
      onSubmit={(command) =>
        send.run({ id: server.id, command }).then(
          () => true,
          () => false,
        )
      }
    />
  );
}
