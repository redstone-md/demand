import type { OnDemandPanel } from "@volt/api";
import { CloudOff, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { ReclaimedNotice } from "@/components/clouds/reclaimed-notice";
import { useNow } from "@/components/servers/console/use-now";
import { useServerText } from "@/lib/i18n/server-text";

/** Seconds as "2 min 5 s" or "40 s". */
function duration(ms: number): string {
  const seconds = Math.max(0, Math.round(ms / 1000));
  const minutes = Math.floor(seconds / 60);
  return minutes > 0 ? `${minutes} min ${seconds % 60} s` : `${seconds} s`;
}

/** The message key for what an idle stop does, by policy and by the machine the server runs on. */
function summary(panel: OnDemandPanel) {
  if (panel.policy === "release") {
    return panel.machine === "cloud" ? "releaseCloud" : panel.machine === "own" ? "releaseOwn" : "releaseNone";
  }
  if (panel.machine === "own") return "sleepOwn";
  if (panel.machine === "none") return "sleepNone";
  return panel.hasBackupTarget ? "sleep" : "sleepNoBackup";
}

/** What happens to the machine when nobody plays, and the timed stages of the latest wake or release. */
export function OnDemandTile({ panel }: { panel: OnDemandPanel }) {
  const t = useTranslations("servers.onDemand");
  const serverText = useServerText();
  const now = useNow(1_000);
  const activity = panel.activity;
  return (
    <BentoTile title={t("title")} icon={CloudOff} className="@4xl:col-span-3">
      <p className="text-sm text-muted-foreground">
        {t(summary(panel))}
      </p>
      <ReclaimedNotice at={panel.reclaimedAt} place="server" />
      {activity ? (
        <div className="grid gap-2">
          <p className="text-sm font-medium">{t(activity.cycle === "wake" ? "lastWake" : "lastRelease")}</p>
          <ol className="grid gap-1 text-sm">
            {activity.stages.map((stage) => {
              const end = stage.endedAt ?? (activity.finishedAt ? null : now);
              return (
                <li key={`${stage.stage}-${stage.startedAt}`} className="flex justify-between gap-3">
                  <span>{t(`stage.${stage.stage}`)}</span>
                  <span className="text-muted-foreground tabular-nums">
                    {end != null ? duration(end - stage.startedAt) : ""}
                  </span>
                </li>
              );
            })}
          </ol>
          {activity.error && (
            <p className="flex items-start gap-2 rounded-lg border border-destructive px-3 py-2 text-xs break-words text-danger">
              <TriangleAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
              {serverText(activity.error)}
            </p>
          )}
        </div>
      ) : (
        <TileEmpty>{t("none")}</TileEmpty>
      )}
    </BentoTile>
  );
}
