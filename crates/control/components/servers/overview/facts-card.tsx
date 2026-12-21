import type { BridgePanel, EggForm, LibraryPanel, MachineChoice, OnDemandPanel, ServerView } from "@volt/api";
import { Archive, Cpu, DoorOpen, Library, MemoryStick, Moon, Tag, type LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { LastBackup } from "@/components/servers/overview/last-backup";
import { formatMemory } from "@/components/servers/memory";
import { isTransitional, runLabel } from "@/components/servers/run-badge";
import { highlights } from "@/components/servers/variables";

interface FactsCardProps {
  server: ServerView;
  egg?: EggForm | null;
  machines: MachineChoice[];
  panel: OnDemandPanel;
  bridge: BridgePanel;
  library?: LibraryPanel | null;
}

function Fact({ icon: Icon, label, href, children }: { icon: LucideIcon; label: string; href?: string; children: ReactNode }) {
  const row = (
    <>
      <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
      <span className="shrink-0 text-muted-foreground">{label}</span>
      <span className="ml-auto min-w-0 truncate text-right font-medium tabular-nums">{children}</span>
    </>
  );
  const frame = "-mx-2 flex min-w-0 items-center gap-2.5 rounded-lg px-2 py-2 text-sm";
  return (
    <li>
      {href ? (
        <Link href={href} className={`${frame} transition-colors outline-none hover:bg-accent/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 motion-reduce:transition-none`}>
          {row}
        </Link>
      ) : (
        <span className={frame}>{row}</span>
      )}
    </li>
  );
}

/** The server in short: version, memory, machine, sleep, what starts it and the last backup; each row opens where it is set. */
export function FactsCard({ server, egg, machines, panel, bridge, library }: FactsCardProps) {
  const t = useTranslations("servers.overview");
  const tJoin = useTranslations("servers.join");
  const label = runLabel(server);
  const woken = bridge.startedByJoin && (label === "online" || isTransitional(label));
  const wakes = bridge.joinStart === "on" || bridge.joinStart === "bridged";
  const can = (capability: ServerView["capabilities"][number]) => server.capabilities.includes(capability);
  const page = (tab: string) => (can("server.settings") ? `/servers/${server.id}/${tab}` : undefined);
  const machine = machines.find((choice) => choice.id === server.machineId)?.name;
  const [version] = highlights(egg?.variables ?? []);
  return (
    <section data-reveal aria-label={t("facts")} className="min-h-0 shrink overflow-y-auto rounded-2xl border bg-card px-5 py-3 @4xl:flex-1">
      <ul className="grid">
        {version && (
          <Fact icon={Tag} label={t("version")} href={page("game")}>
            {version.value}
          </Fact>
        )}
        <Fact icon={MemoryStick} label={t("memory")} href={page("settings")}>
          {formatMemory(server.memoryMb)}
        </Fact>
        <Fact icon={Cpu} label={t("machine")} href={server.machineId && machine ? `/machines/${server.machineId}` : undefined}>
          {machine ?? (server.machineId ? "—" : t("placedAtStart"))}
        </Fact>
        <Fact icon={Moon} label={t("sleep")} href={page("settings")}>
          {server.idleAfter ? t(panel.policy === "release" ? "releasesAfter" : "sleepsAfter", { minutes: server.idleAfter }) : t("neverSleeps")}
        </Fact>
        {bridge.joinStart !== "unsupported" && (
          <Fact icon={DoorOpen} label={tJoin("fact")} href={page("settings")}>
            {tJoin(woken ? "factWoken" : wakes ? "factOn" : "factOff")}
          </Fact>
        )}
        {library && (
          <Fact icon={Library} label={t("library")} href={`/libraries/${library.id}`}>
            {t("libraryPlaces", { name: library.name, running: library.running, max: library.maxRunning })}
          </Fact>
        )}
        {can("server.backups") && (
          <Fact icon={Archive} label={t("backup")} href={`/servers/${server.id}/backups`}>
            {panel.hasBackupTarget ? <LastBackup serverId={server.id} /> : t("noBackups")}
          </Fact>
        )}
      </ul>
    </section>
  );
}
