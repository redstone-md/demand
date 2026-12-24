import type { CheckProblem, CheckView, SnapshotView } from "@volt/api";
import { DatabaseBackup, ShieldAlert, ShieldCheck } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { useDaysAgo } from "@/components/servers/backups/use-days-ago";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";

interface CheckStatusProps {
  snapshots: SnapshotView[] | null | undefined;
  checks: CheckView[];
  /** The last check, if it failed and nothing was backed up since. */
  broken: CheckView | null;
  canBackUp: boolean;
  onBackUp: () => void;
}

/** Says whether the newest backup was restored on trial; a failure is an alert with what to do about it. */
export function CheckStatus({ snapshots, checks, broken, canBackUp, onBackUp }: CheckStatusProps) {
  const t = useTranslations("storage.backups.check");
  const daysAgo = useDaysAgo();
  if (broken?.problem) {
    const problem: CheckProblem = broken.problem;
    return (
      <div role="alert" className="flex flex-wrap items-start gap-3 rounded-xl border border-danger/50 bg-danger/10 px-4 py-3 text-sm">
        <ShieldAlert className="mt-0.5 size-4 shrink-0 text-danger" aria-hidden="true" />
        <div className="grid min-w-0 flex-1 basis-60 gap-1">
          <p className="font-medium">{t("broken", { when: daysAgo(broken.at) })}</p>
          <p>
            {t(`problems.${problem}`)} {t(`advice.${problem}`)}
          </p>
          {broken.detail && <p className="font-mono text-xs break-all text-muted-foreground">{broken.detail}</p>}
        </div>
        {problem !== "password" && (
          <Button size="sm" onClick={onBackUp} disabled={!canBackUp}>
            <DatabaseBackup /> {t("backUp")}
          </Button>
        )}
      </div>
    );
  }
  const newest = snapshots?.[0];
  if (!newest) return null;
  const last = checks.find((check) => check.snapshotId === newest.id);
  const line = (icon: ReactNode, text: string) => (
    <p className="flex items-start gap-2 text-sm">
      {icon} <span className="min-w-0">{text}</span>
    </p>
  );
  if (last) return line(<ShieldCheck className="mt-0.5 size-4 shrink-0 text-link" aria-hidden="true" />, t("passed", { when: daysAgo(last.at) }));
  const earlier = checks.find((check) => !check.problem);
  return line(
    <ShieldCheck className="mt-0.5 size-4 shrink-0 text-muted-foreground" aria-hidden="true" />,
    earlier ? t("earlier", { when: daysAgo(earlier.at) }) : t("never"),
  );
}

/** How the check of one snapshot ended, beside it in the list. */
export function CheckBadge({ check }: { check: CheckView | undefined }) {
  const t = useTranslations("storage.backups.check");
  const daysAgo = useDaysAgo();
  if (!check) return null;
  if (check.problem) {
    return (
      <Badge variant="outline" className="border-danger/50 text-danger">
        <ShieldAlert aria-hidden="true" /> {t("badgeBroken")}
      </Badge>
    );
  }
  return (
    <Badge variant="outline" className="h-auto shrink whitespace-normal">
      <ShieldCheck aria-hidden="true" /> {t("badge", { when: daysAgo(check.at) })}
    </Badge>
  );
}
