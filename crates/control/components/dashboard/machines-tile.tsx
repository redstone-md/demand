import type { MachineView } from "@volt/api";
import { Cpu } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { UsageBar } from "@/components/app/usage-bar";
import { formatBytes } from "@/components/machines/format";
import { MachineStatus } from "@/components/machines/status-badge";

const SHOWN = 4;

/** The owner's machines with the memory they use now; connected ones first. */
export function MachinesTile({ machines }: { machines: MachineView[] }) {
  const t = useTranslations("dashboard.machines");
  const shown = [...machines].sort((a, b) => Number(b.online) - Number(a.online)).slice(0, SHOWN);
  return (
    <BentoTile title={t("title")} icon={Cpu} action={{ href: "/machines", label: t("action") }}>
      {shown.length === 0 && <TileEmpty>{t("empty")}</TileEmpty>}
      <ul className="grid gap-4">
        {shown.map((machine) => {
          const total = machine.facts.memoryBytes;
          const used = machine.memoryAvailableBytes == null ? undefined : Math.max(0, total - machine.memoryAvailableBytes);
          return (
            <li key={machine.id} className="grid min-w-0 gap-2">
              <div className="flex items-center gap-3">
                <Link href={`/machines/${machine.id}`} className="min-w-0 flex-1 truncate text-sm font-medium underline-offset-4 hover:underline">
                  {machine.name}
                </Link>
                <MachineStatus online={machine.online} />
              </div>
              {used !== undefined && total > 0 && (
                <>
                  <UsageBar label={t("memoryOf", { name: machine.name })} percent={(used / total) * 100} />
                  <p className="text-xs text-muted-foreground tabular-nums">
                    {t("memory", { used: formatBytes(used), total: formatBytes(total) })}
                  </p>
                </>
              )}
            </li>
          );
        })}
      </ul>
    </BentoTile>
  );
}
