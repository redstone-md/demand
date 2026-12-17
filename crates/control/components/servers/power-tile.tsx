import type { MachineChoice, ServerView } from "@volt/api";
import { Power } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { isTransitional, RunBadge, runLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";

/** The hero tile of a server: its phase and address, or what to do before it can start. The buttons sit in the header. */
export function PowerTile({ server, machines }: { server: ServerView; machines: MachineChoice[] }) {
  const t = useTranslations("servers.detail");
  const label = runLabel(server);
  const machine = machines.find((choice) => choice.id === server.machineId);
  const name = machine?.name ?? server.machineId ?? "";
  return (
    <BentoTile title={t("power")} icon={Power} tone="hero" className="lg:col-span-2">
      <div>
        <RunBadge server={server} />
      </div>
      {label === "noMachine" ? (
        <>
          <TileEmpty>{t("noMachineText")}</TileEmpty>
          <div className="flex flex-wrap gap-2">
            <Button asChild>
              <Link href={`/servers/${server.id}/settings`}>{t("placeIt")}</Link>
            </Button>
            <Button asChild variant="outline">
              <Link href="/machines">{t("machines")}</Link>
            </Button>
          </div>
        </>
      ) : (
        <>
          {server.machineId ? (
            <div className="grid gap-1">
              <p className="text-sm text-muted-foreground">{t("address")}</p>
              <p className="font-mono text-sm font-medium">{t("addressValue", { machine: name, port: server.port })}</p>
            </div>
          ) : (
            <TileEmpty>{t("autoText")}</TileEmpty>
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
