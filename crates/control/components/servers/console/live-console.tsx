import { sendConsole, type EggForm, type MachineChoice, type ServerView } from "@volt/api";
import { useCallback, useDeferredValue, useMemo, useState, useSyncExternalStore } from "react";
import { useTranslations } from "use-intl";
import { useAction } from "volt-rs/actions";

import { PowerButtons } from "@/components/servers/power-buttons";
import { runLabel } from "@/components/servers/run-badge";

import { CommandPrompt } from "./command-prompt";
import { ConsoleHeader } from "./console-header";
import { ConsoleLog } from "./console-log";
import { ConsoleRail } from "./console-rail";
import { passesLevel, saveText, type LevelFilter } from "./format";
import { rosterOf } from "./players";
import { useConsoleFeed } from "./use-console-feed";
import { useDescribe } from "./use-describe";

const VERSION_VARIABLE = /VERSION|BUILD/i;

interface LiveConsoleProps {
  server: ServerView;
  egg: EggForm | null | undefined;
  machines: MachineChoice[];
}

/** A server's console: the polled log with filter and download, the command field, and a rail of facts. */
export function LiveConsole({ server, egg, machines }: LiveConsoleProps) {
  const t = useTranslations("servers.console");
  const feed = useConsoleFeed(server.id, server.run);
  const { buffer } = feed;
  const version = useSyncExternalStore(buffer.subscribe, buffer.getVersion, buffer.getVersion);
  const describe = useDescribe();
  const send = useAction(sendConsole);
  const [query, setQuery] = useState("");
  const [level, setLevel] = useState<LevelFilter>("all");
  const [command, setCommand] = useState("");
  const deferredQuery = useDeferredValue(query.trim().toLowerCase());

  const rows = useMemo(() => {
    if (!deferredQuery && level === "all") return buffer.entries;
    return buffer.entries.filter(
      (entry) => passesLevel(entry, level) && (!deferredQuery || describe(entry).toLowerCase().includes(deferredQuery)),
    );
    // `version` stands for the buffer's contents, which change in place.
  }, [buffer, version, deferredQuery, level, describe]);
  const roster = useMemo(() => rosterOf(buffer.entries), [buffer, version]);

  const label = runLabel({ ...server, run: feed.run });
  const running = label === "online";
  const reason = !server.machineId
    ? t("noMachine")
    : !feed.online
      ? t("offline")
      : running
        ? null
        : label === "starting" || label === "installing" || label === "waking"
          ? t("starting")
          : t("stopped");

  const download = useCallback(() => {
    const text = buffer.entries.map((entry) => `[${new Date(entry.at).toISOString()}] ${describe(entry)}`).join("\n");
    saveText(`${server.name.replace(/[\\/:*?"<>|]+/g, "_")}-console.log`, `${text}\n`);
  }, [buffer, describe, server.name]);

  const machine = machines.find((choice) => choice.id === server.machineId);
  const address = server.machineId ? `${machine?.name ?? server.machineId}:${server.port}` : null;
  const gameVersion = egg?.variables.find((v) => VERSION_VARIABLE.test(v.field) && v.value)?.value ?? null;

  const empty =
    buffer.entries.length > 0 ? (
      t("noMatch")
    ) : !feed.online || !server.machineId ? (
      reason
    ) : (
      <div className="grid justify-items-center gap-3">
        <p>{t("empty")}</p>
        {label === "offline" || label === "failed" ? (
          <>
            <p>{t("emptyStopped")}</p>
            <PowerButtons server={{ ...server, run: feed.run }} />
          </>
        ) : null}
      </div>
    );

  return (
    <div className="grid min-h-0 flex-1 gap-3.5 @max-4xl:grid-rows-[auto_minmax(0,1fr)] @4xl:grid-cols-[minmax(0,1fr)_17rem]">
      <section
        aria-label={t("label")}
        className="flex min-h-80 min-w-0 flex-col overflow-hidden rounded-2xl border bg-console text-console-foreground @max-4xl:order-2 tall:min-h-0"
      >
        <ConsoleHeader
          count={buffer.entries.length}
          query={query}
          onQuery={setQuery}
          level={level}
          onLevel={setLevel}
          reconnecting={feed.reconnecting}
          onDownload={buffer.entries.length > 0 ? download : null}
        />
        <ConsoleLog
          rows={rows}
          version={version}
          newest={buffer.entries.at(-1)?.key ?? -1}
          label={t("label")}
          sentenceOf={describe}
          empty={empty}
        />
        <CommandPrompt
          serverId={server.id}
          disabledReason={reason}
          players={roster.names}
          value={command}
          onValue={setCommand}
          pending={send.pending}
          error={send.error instanceof Error ? (send.fieldErrors?.command?.[0] ?? send.error.message) : undefined}
          onSend={(line) =>
            send.run({ id: server.id, command: line }).then(
              () => true,
              () => false,
            )
          }
        />
      </section>
      <ConsoleRail
        address={address}
        version={gameVersion}
        status={label}
        roster={roster}
        players={feed.players}
        onlineSince={feed.onlineSince}
        contactAt={feed.contactAt}
        buffered={buffer.entries.length}
        limit={buffer.capacity}
        onCommand={setCommand}
      />
    </div>
  );
}
