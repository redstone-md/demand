import type { ProcessUsage } from "@volt/api";
import { ListTree } from "lucide-react";
import { useTranslations } from "use-intl";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { formatBytes, formatShare } from "@/components/machines/format";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

/** The programs that keep the machine busy, from the last heartbeat: CPU share and memory. */
export function ProcessList({ processes, className }: { processes: ProcessUsage[]; className?: string }) {
  const t = useTranslations("machines.detail");
  return (
    <BentoTile title={t("processes")} icon={ListTree} className={className}>
      {processes.length === 0 ? (
        <TileEmpty>{t("processesEmpty")}</TileEmpty>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead className="h-8 pl-0">{t("program")}</TableHead>
              <TableHead className="h-8 text-right">{t("cpu")}</TableHead>
              <TableHead className="h-8 pr-0 text-right">{t("memory")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {processes.map((process) => (
              <TableRow key={process.name}>
                <TableCell className="max-w-0 py-2 pl-0">
                  <span className="block truncate font-medium" title={process.name}>
                    {process.name}
                  </span>
                  <span className="text-xs text-muted-foreground">{t("instances", { count: process.count })}</span>
                </TableCell>
                <TableCell className="py-2 text-right tabular-nums">{formatShare(process.cpu)}</TableCell>
                <TableCell className="py-2 pr-0 text-right tabular-nums">{formatBytes(process.memoryBytes)}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </BentoTile>
  );
}
