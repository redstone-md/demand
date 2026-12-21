import type { StorageKind, TargetSpace } from "@volt/api";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { Progress } from "@/components/ui/progress";
import { cn } from "@/lib/utils";

/** Used and free space of a target, and what Demand's backups take in it. */
export function SpaceBar({ space, kind }: { space: TargetSpace; kind: StorageKind }) {
  const t = useTranslations("storage.space");
  const total = space.totalBytes ?? undefined;
  const used = space.usedBytes ?? undefined;
  const share = total && used !== undefined ? Math.min(100, (used / total) * 100) : undefined;
  const full = kind === "managed" && space.freeBytes === 0;
  const backups = t("backups", { size: formatBytes(space.repositoryBytes) });
  return (
    <div className="grid gap-1.5">
      {share !== undefined && total !== undefined && used !== undefined && (
        <>
          <Progress
            value={share}
            aria-label={t("label")}
            aria-valuetext={t("of", { used: formatBytes(used), total: formatBytes(total) })}
            className={cn(space.nearlyFull && "[&>[data-slot=progress-indicator]]:bg-danger")}
          />
          <p className="flex flex-wrap justify-between gap-x-3 text-xs text-muted-foreground">
            <span>{t("of", { used: formatBytes(used), total: formatBytes(total) })}</span>
            {space.freeBytes != null && <span>{t("free", { free: formatBytes(space.freeBytes) })}</span>}
          </p>
        </>
      )}
      <p className="text-xs text-muted-foreground">
        {backups}
        {kind === "s3" && ` · ${t("noQuota")}`}
        {kind === "local" && share === undefined && ` · ${t("unknown")}`}
      </p>
      {full && (
        <p role="alert" className="text-sm text-danger">
          {t("full")}
        </p>
      )}
      {space.nearlyFull && !full && (
        <p role="alert" className="text-sm text-danger">
          {t("nearlyFull")}
        </p>
      )}
    </div>
  );
}
