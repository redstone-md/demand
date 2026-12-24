import type { BackupJob } from "@volt/api";
import { CircleAlert, CircleCheck, Clock } from "lucide-react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { formatBytes } from "@/components/machines/format";
import { Progress } from "@/components/ui/progress";
import { useServerText } from "@/lib/i18n/server-text";

/** The latest job of the server: its stage and progress while it runs, then how it ended. */
export function JobStatus({ job }: { job: BackupJob }) {
  const t = useTranslations("storage.backups");
  const serverText = useServerText();
  const label = t(`jobs.${job.kind}`);
  const ended = { snapshot: t("jobs.doneSnapshot"), restore: t("jobs.doneRestore"), delete: t("jobs.doneDelete"), check: t("jobs.doneCheck") };
  if (job.state === "done" || job.state === "failed" || job.state === "postponed") {
    const done = job.state === "done";
    const Icon = { done: CircleCheck, failed: CircleAlert, postponed: Clock }[job.state];
    const color = { done: "text-link", failed: "text-danger", postponed: "text-muted-foreground" }[job.state];
    return (
      <div role="status" className="flex items-start gap-2 rounded-xl border bg-muted/30 px-4 py-3 text-sm">
        <Icon className={`mt-0.5 size-4 shrink-0 ${color}`} aria-hidden="true" />
        <p className="min-w-0">
          <span className="font-medium">
            {done ? ended[job.kind] : `${label}: ${t(`jobs.${job.state === "failed" ? "failed" : "postponed"}`)}`}
          </span>
          {!done && <span className="block break-words text-muted-foreground">{serverText(job.error)}</span>}
        </p>
      </div>
    );
  }
  const stages = ["scan", "repair", "backup", "verify", "forget", "prepare", "restore", "delete", "trial", "compare", "diagnose"] as const;
  const stage = stages.find((known) => known === job.stage);
  const bytes = job.bytesTotal > 0 ? `${formatBytes(job.bytesDone)} / ${formatBytes(job.bytesTotal)}` : "";
  return (
    <div className="grid gap-2 rounded-xl border border-primary/40 bg-primary/10 px-4 py-3">
      <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
        <span className="flex items-center gap-2 font-medium">
          <CubeSpinner />
          {label}
          <span className="font-normal text-muted-foreground">
            {job.state === "queued" ? t("jobs.queued") : stage ? t(`stages.${stage}`) : ""}
          </span>
        </span>
        <span className="font-mono text-xs tabular-nums text-muted-foreground">
          {bytes} {job.state === "running" && `${job.percent}%`}
        </span>
      </div>
      <Progress value={job.percent} aria-label={label} />
      {/* Only the stage is announced; byte counts change on every poll and would repeat endlessly. */}
      <span role="status" className="sr-only">
        {label} {job.state === "queued" ? t("jobs.queued") : stage ? t(`stages.${stage}`) : ""}
      </span>
    </div>
  );
}
