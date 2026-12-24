import type { CheckView, SnapshotView } from "@volt/api";
import { History } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { formatBytes, formatMoment } from "@/components/machines/format";
import { CheckBadge } from "@/components/servers/backups/check-status";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

interface SnapshotTableProps {
  snapshots: SnapshotView[];
  checks: CheckView[];
  /** Restores need the server stopped and no job running. */
  canRestore: boolean;
  onRestore: (snapshot: SnapshotView) => void;
}

/** Snapshots, newest first, with their size and a restore button each. */
export function SnapshotTable({ snapshots, checks, canRestore, onRestore }: SnapshotTableProps) {
  const t = useTranslations("storage.backups");
  const locale = useLocale();
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>{t("time")}</TableHead>
          <TableHead className="hidden text-right @xl:table-cell">{t("files")}</TableHead>
          <TableHead className="text-right">{t("size")}</TableHead>
          <TableHead>
            <span className="sr-only">{t("restore")}</span>
          </TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {snapshots.map((snapshot, index) => (
          <TableRow key={snapshot.id}>
            <TableCell className="whitespace-normal">
              <div className="flex flex-wrap items-center gap-2">
                <span>{formatMoment(snapshot.time, locale)}</span>
                {index === 0 && <Badge variant="secondary">{t("latest")}</Badge>}
                {snapshot.afterCrash && (
                  <Badge variant="outline" title={t("afterCrashHint")}>
                    {t("afterCrash")}
                  </Badge>
                )}
                <CheckBadge check={checks.find((check) => check.snapshotId === snapshot.id)} />
              </div>
              <span className="font-mono text-xs text-muted-foreground">{snapshot.id.slice(0, 8)}</span>
            </TableCell>
            <TableCell className="hidden text-right tabular-nums @xl:table-cell">{snapshot.files.toLocaleString(locale)}</TableCell>
            <TableCell className="text-right tabular-nums">{formatBytes(snapshot.bytes)}</TableCell>
            <TableCell className="text-right">
              <Button size="sm" variant="outline" disabled={!canRestore} onClick={() => onRestore(snapshot)}
                aria-label={t("restoreOne", { time: formatMoment(snapshot.time, locale) })}
              >
                <History /> <span className="@max-xl:sr-only">{t("restore")}</span>
              </Button>
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
