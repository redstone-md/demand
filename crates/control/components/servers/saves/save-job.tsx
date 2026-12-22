import type { SaveJob } from "@volt/api";
import { CircleAlert, X } from "lucide-react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";

interface SaveJobStripProps {
  job: SaveJob;
  onDismiss: () => void;
}

/** The change that runs on the saves with its stage, or why the last one failed. */
export function SaveJobStrip({ job, onDismiss }: SaveJobStripProps) {
  const t = useTranslations("saves");
  const common = useTranslations("common");
  const serverText = useServerText();
  const name = job.name || t("facts.unnamed");
  if (job.state === "failed") {
    return (
      <div role="alert" className="flex shrink-0 items-start gap-3 rounded-xl border border-danger/40 bg-danger/10 py-2.5 pr-2 pl-4 text-sm">
        <CircleAlert className="mt-0.5 size-4 shrink-0 text-danger" aria-hidden="true" />
        <p className="min-w-0 flex-1">
          <span className="font-medium">{t(`jobs.${job.kind}Failed`, { name })}</span>
          <span className="block break-words text-muted-foreground">{serverText(job.message)}</span>
        </p>
        <Button size="icon" variant="ghost" className="-my-1 size-8 shrink-0" onClick={onDismiss} aria-label={common("close")}>
          <X />
        </Button>
      </div>
    );
  }
  return (
    <div role="status" className="flex shrink-0 items-center gap-3 rounded-xl border border-primary/40 bg-primary/10 px-4 py-2.5 text-sm">
      <CubeSpinner className="shrink-0 text-primary" />
      <span className="min-w-0 flex-1 truncate font-medium">{t(`jobs.${job.kind}`, { name })}</span>
      <span className="shrink-0 text-muted-foreground">{t(`stages.${job.stage}`)}</span>
    </div>
  );
}
