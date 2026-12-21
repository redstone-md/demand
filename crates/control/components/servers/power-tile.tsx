import type { MachineChoice, ServerView } from "@volt/api";
import { Power } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { isTransitional, RunBadge, runLabel } from "@/components/servers/run-badge";
import { SleepCountdown } from "@/components/servers/sleep-countdown";
import { Button } from "@/components/ui/button";

/** The hero tile of a server: its phase and connect address (its domain, else its public IP, else the machine), or what to do before it can start. The buttons sit in the header. */
export function PowerTile(props: { server: ServerView; machines: MachineChoice[]; connect?: string | null; startedByJoin?: boolean }) {
  const { server, machines, connect, startedByJoin } = props;
  const t = useTranslations("servers.detail");
  const tIdle = useTranslations("servers.idle");
  const tJoin = useTranslations("servers.join");
  const players = server.players;
  const label = runLabel(server);
  const machine = machines.find((choice) => choice.id === server.machineId);
  const name = machine?.name ?? server.machineId ?? "";
  // An automatic server's machine may be a cloud one that is still booting: its id or name is no address then.
  // Viewers without settings get no machines list, so the wake phase stands in for the machine's state.
  const known = !server.autoPlaced || (machine ? machine.online : label !== "waking");
  const address = connect ?? (known ? t("addressValue", { machine: name, port: server.port }) : t("addressPending"));
  return (
    <BentoTile title={t("power")} icon={Power} tone="hero" className="@4xl:col-span-2">
      <div>
        <RunBadge server={server} />
      </div>
      {startedByJoin && (label === "online" || isTransitional(label)) && (
        <p className="text-sm text-muted-foreground">{tJoin("woken")}</p>
      )}
      {label === "noMachine" ? (
        <>
          <TileEmpty>{t("noMachineText")}</TileEmpty>
          {server.capabilities.includes("server.settings") && (
          <div className="flex flex-wrap gap-2">
            <Button asChild>
              <Link href={`/servers/${server.id}/settings`}>{t("placeIt")}</Link>
            </Button>
            <Button asChild variant="outline">
              <Link href="/machines">{t("machines")}</Link>
            </Button>
          </div>
          )}
        </>
      ) : (
        <>
          {connect || server.machineId ? (
            <div className="grid gap-1">
              <p className="text-sm text-muted-foreground">{t("address")}</p>
              <p className={connect || known ? "font-mono text-sm font-medium break-all" : "text-sm text-muted-foreground"}>
                {address}
              </p>
            </div>
          ) : (
            <TileEmpty>{t("autoText")}</TileEmpty>
          )}
          {label === "online" && (
            <div className="grid gap-1">
              <p className="text-sm text-muted-foreground">{tIdle("players")}</p>
              <p className="text-sm font-medium tabular-nums">
                {!players
                  ? tIdle("unknown")
                  : players.max
                    ? tIdle("onlineMax", { online: players.online, max: players.max })
                    : tIdle("online", { online: players.online })}
              </p>
              <SleepCountdown sleepsAt={players?.sleepsAt} />
            </div>
          )}
          {label === "machineOffline" && <TileEmpty>{t("machineOfflineText", { machine: name })}</TileEmpty>}
          {label === "failed" && server.run?.detail && (
            <p className="rounded-lg border border-destructive px-3 py-2 font-mono text-xs break-words text-danger">
              {t("failedText", { detail: server.run.detail })}
            </p>
          )}
          {label === "waking" && <TileEmpty>{t("wakingText")}</TileEmpty>}
          {label === "installing" && <TileEmpty>{t("firstStart")}</TileEmpty>}
          {(label === "online" || (isTransitional(label) && label !== "waking")) && <TileEmpty>{t("killHint")}</TileEmpty>}
        </>
      )}
    </BentoTile>
  );
}
