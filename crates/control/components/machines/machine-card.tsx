import type { MachineView } from "@volt/api";
import { Cpu, HardDrive, MemoryStick } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { formatBytes, formatMoment } from "@/components/machines/format";
import { OsIcon } from "@/components/machines/os-icon";
import { EntranceBadge } from "@/components/machines/entrance-badge";
import { BridgeBadge } from "@/components/machines/bridge-badge";
import { MachineStatus } from "@/components/machines/status-badge";
import { RoomBar } from "@/components/room/room-bar";
import { RoomNames } from "@/components/room/room-strip";
import { OwnerBadge } from "@/components/team/owner-badge";

/** One machine in the list: name, host, status, hardware and when it was last online; the card opens it. */
export function MachineCard({ machine }: { machine: MachineView }) {
  const t = useTranslations("machines");
  const locale = useLocale();
  const { facts } = machine;
  const connected = facts.agentVersion !== "";
  const seen = machine.online
    ? t("onlineSince", { time: formatMoment(machine.onlineSince ?? 0, locale) })
    : machine.lastSeenAt
      ? t("lastSeen", { time: formatMoment(machine.lastSeenAt, locale) })
      : t("neverConnected");
  return (
    <li className="min-w-0">
      <Link
        href={`/machines/${machine.id}`}
        className="flex h-full flex-col gap-4 rounded-2xl border bg-card p-5 transition-colors hover:border-primary/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
      >
        <div className="flex flex-wrap items-start gap-3">
          <OsIcon distribution={facts.distribution} os={facts.os} />
          <div className="min-w-0 flex-1 basis-40">
            <h2 className="truncate font-semibold">{machine.name}</h2>
            <p className="truncate text-sm text-muted-foreground">{connected ? `${facts.hostname} · ${facts.os}` : t("waiting")}</p>
          </div>
          <div className="flex flex-wrap gap-1.5 @xl:shrink-0 @xl:flex-col @xl:items-end">
            <MachineStatus online={machine.online} />
            <OwnerBadge owner={machine.owner} />
            {machine.entrance?.open ? (
              <EntranceBadge />
            ) : (
              <BridgeBadge count={machine.bridgeFor} traffic={machine.bridgeTraffic} />
            )}
          </div>
        </div>
        {connected && (
          <dl className="grid grid-cols-3 gap-2 text-xs">
            <Fact icon={Cpu} label={t("detail.cpus")} value={String(facts.cpus)} />
            <Fact icon={MemoryStick} label={t("detail.memory")} value={formatBytes(facts.memoryBytes)} />
            <Fact icon={HardDrive} label={t("detail.disk")} value={formatBytes(facts.diskBytes)} />
          </dl>
        )}
        {machine.room && (
          <div className="grid gap-2">
            <RoomBar room={machine.room} />
            <RoomNames room={machine.room} />
          </div>
        )}
        <p className="mt-auto border-t pt-3 text-xs text-muted-foreground">{seen}</p>
      </Link>
    </li>
  );
}

function Fact({ icon: Icon, label, value }: { icon: typeof Cpu; label: string; value: string }) {
  return (
    <div className="min-w-0 rounded-lg border bg-muted/40 px-2.5 py-1.5">
      <dt className="flex items-center gap-1 text-muted-foreground">
        <Icon className="size-3" aria-hidden="true" />
        <span className="truncate">{label}</span>
      </dt>
      <dd className="truncate font-medium tabular-nums">{value}</dd>
    </div>
  );
}
