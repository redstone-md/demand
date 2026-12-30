import { ArrowDownUp, Cpu, HardDrive, MemoryStick, Network } from "lucide-react";
import { useTranslations } from "use-intl";

import { RailFact } from "@/components/servers/console/rail-fact";
import { cn } from "@/lib/utils";

import { formatCpus, formatRate, formatSize, memoryIsShort } from "./format";
import { useUsage } from "./use-usage";

/** What the running server uses now, as rows of the console's rail; nothing from an agent that cannot tell. */
export function UsageFacts({ serverId, running }: { serverId: string; running: boolean }) {
  const t = useTranslations("servers.usage");
  const usage = useUsage(serverId, running);
  const point = usage?.points.at(-1);
  if (!running || usage?.outdated) return null;
  const pair = (from: number | null | undefined, to: number | null | undefined, labels: [string, string]) => (
    <span className="truncate text-xs tabular-nums">
      <span className="sr-only">{labels[0]} </span>
      <span aria-hidden="true">↓ </span>
      {formatRate(from)}
      <span className="sr-only">, {labels[1]} </span>
      <span aria-hidden="true"> ↑ </span>
      {formatRate(to)}
    </span>
  );
  return (
    <>
      <RailFact icon={Cpu} label={t("cpu")}>
        <span className="tabular-nums">{point ? formatCpus(point.cpus) : "—"}</span>
      </RailFact>
      <RailFact icon={MemoryStick} label={t("memory")}>
        <span className={cn("tabular-nums", memoryIsShort(point, usage) && "text-danger")}>
          {point ? formatSize(point.memoryBytes) : "—"}
          {point && usage?.memoryLimitBytes ? ` / ${formatSize(usage.memoryLimitBytes)}` : null}
        </span>
      </RailFact>
      <RailFact icon={HardDrive} label={t("disk")}>
        <span className="tabular-nums">{usage?.diskBytes == null ? "—" : formatSize(usage.diskBytes)}</span>
      </RailFact>
      {point?.read != null && (
        <RailFact icon={ArrowDownUp} label={t("ioShort")}>
          {pair(point.read, point.written, [t("read"), t("written")])}
        </RailFact>
      )}
      <RailFact icon={Network} label={t("network")}>
        {point ? pair(point.received, point.sent, [t("received"), t("sent")]) : "—"}
      </RailFact>
    </>
  );
}
