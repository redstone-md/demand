import type { BridgePanel, CrashView, EggForm, MachineChoice, OnDemandPanel, RoomPanel, ServerView } from "@volt/api";
import { Archive, Cpu, DoorOpen, Gauge, MemoryStick, Moon, Tag, TriangleAlert, type LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { useFormatter, useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { useNow } from "@/components/servers/console/use-now";
import { CrashDialog } from "@/components/servers/overview/crash-dialog";
import { LastBackup } from "@/components/servers/overview/last-backup";
import { formatMemory } from "@/components/servers/memory";
import { RoomBar, RoomLeft } from "@/components/room/room-bar";
import { isTransitional, runLabel } from "@/components/servers/run-badge";
import { gameVersion } from "@/components/servers/variables";

interface FactsCardProps {
  server: ServerView;
  egg?: EggForm | null;
  machines: MachineChoice[];
  panel: OnDemandPanel;
  bridge: BridgePanel;
  room: RoomPanel;
  /** The last crashes, newest first. */
  crashes: CrashView[];
}

interface FactProps {
  icon: LucideIcon;
  label: string;
  href?: string;
  /** Puts the row in something it opens, such as a dialog. */
  opens?: (row: ReactNode) => ReactNode;
  children: ReactNode;
}

function Fact({ icon: Icon, label, href, opens, children }: FactProps) {
  const row = (
    <>
      <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
      <span className="shrink-0 text-muted-foreground">{label}</span>
      <span className="ml-auto min-w-0 truncate text-right font-medium tabular-nums">{children}</span>
    </>
  );
  const frame = "-mx-2 flex min-w-0 items-center gap-2.5 rounded-lg px-2 py-2 text-sm";
  const active = `${frame} transition-colors outline-none hover:bg-accent/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 motion-reduce:transition-none`;
  return (
    <li>
      {opens ? (
        opens(
          <button type="button" className={`${active} w-[calc(100%+1rem)] cursor-pointer`}>
            {row}
          </button>,
        )
      ) : href ? (
        <Link href={href} className={active}>
          {row}
        </Link>
      ) : (
        <span className={frame}>{row}</span>
      )}
    </li>
  );
}

/** The server in short: version, memory, machine, sleep, what starts it and the last backup; each row opens where it is set. */
export function FactsCard({ server, egg, machines, panel, bridge, room, crashes }: FactsCardProps) {
  const format = useFormatter();
  const now = useNow(60_000);
  const t = useTranslations("servers.overview");
  const tJoin = useTranslations("servers.join");
  const label = runLabel(server);
  const up = label === "online" || isTransitional(label);
  const woken = bridge.startedByJoin && up;
  const wakes = bridge.joinStart === "on" || bridge.joinStart === "bridged";
  const can = (capability: ServerView["capabilities"][number]) => server.capabilities.includes(capability);
  const page = (tab: string) => (can("server.settings") ? `/servers/${server.id}/${tab}` : undefined);
  const machine = machines.find((choice) => choice.id === server.machineId)?.name;
  const { limit } = room;
  // Only a server with a chosen machine belongs to one; the others run wherever there is room.
  const place = up ? "runsOn" : server.autoPlaced && server.machineId ? "lastRanOn" : "machine";
  const version = gameVersion(egg?.variables ?? []);
  return (
    <section data-reveal aria-label={t("facts")} className="min-h-0 shrink overflow-y-auto rounded-2xl border bg-card px-5 py-3 @max-4xl:shrink-0 @4xl:flex-1">
      <ul className="grid">
        {version && (
          <Fact icon={Tag} label={t("version")} href={page("game")}>
            {version}
          </Fact>
        )}
        <Fact icon={MemoryStick} label={t("memory")} href={page("settings")}>
          {formatMemory(server.memoryMb)}
        </Fact>
        <Fact icon={Cpu} label={t(place)} href={server.machineId && machine ? `/machines/${server.machineId}` : undefined}>
          {machine ?? room.machine?.name ?? (server.machineId ? "—" : t("placedAtStart"))}
        </Fact>
        {room.machine && (
          <li className="grid gap-1.5 pt-1 pb-2">
            <RoomBar room={room.machine} />
            <RoomLeft room={room.machine} className="text-xs text-muted-foreground" />
          </li>
        )}
        <Fact icon={Moon} label={t("sleep")} href={page("settings")}>
          {server.idleAfter ? t(panel.policy === "release" ? "releasesAfter" : "sleepsAfter", { minutes: server.idleAfter }) : t("neverSleeps")}
        </Fact>
        {bridge.joinStart !== "unsupported" && (
          <Fact icon={DoorOpen} label={tJoin("fact")} href={page("settings")}>
            {tJoin(woken ? "factWoken" : wakes ? "factOn" : "factOff")}
          </Fact>
        )}
        {limit && (
          <Fact icon={Gauge} label={t("limit")} href={limit.manage ? `/machines/limits/${limit.id}` : undefined}>
            {t("limitPlaces", { name: limit.name, running: limit.running, max: limit.maxRunning })}
          </Fact>
        )}
        {can("server.backups") && (
          <Fact icon={Archive} label={t("backup")} href={`/servers/${server.id}/backups`}>
            {panel.hasBackupTarget ? <LastBackup serverId={server.id} /> : t("noBackups")}
          </Fact>
        )}
        {crashes.length > 0 && (
          <Fact
            icon={TriangleAlert}
            label={t("lastCrash")}
            opens={(row) => (
              <CrashDialog server={server} crashes={crashes}>
                {row}
              </CrashDialog>
            )}
          >
            {now === null ? "—" : format.relativeTime(new Date(crashes[0].at), new Date(now))}
          </Fact>
        )}
      </ul>
    </section>
  );
}
