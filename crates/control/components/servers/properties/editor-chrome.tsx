import { Check, FileWarning, RefreshCw, RotateCcw, Save, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Skeleton } from "@/components/ui/skeleton";

/** Before the file is read: skeletons while loading, or the error with Retry. Nothing can be saved then,
 * since saving over a file that never loaded would drop every key the owner did not touch. */
export function EditorStates({ error, onRetry }: { error?: string; onRetry: () => void }) {
  const t = useTranslations("properties");
  if (error === undefined) {
    return (
      <div className="flex flex-col gap-4" aria-busy="true" aria-label={t("loading")}>
        <Skeleton className="h-9 w-full max-w-md" />
        {[0, 1].map((card) => (
          <div key={card} className="grid gap-4 rounded-2xl border bg-card p-6 @xl:grid-cols-2">
            <Skeleton className="h-9 w-56 @xl:col-span-2" />
            <Skeleton className="h-16" />
            <Skeleton className="h-16" />
          </div>
        ))}
      </div>
    );
  }
  return (
    <Empty className="rounded-2xl border bg-card">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <FileWarning />
        </EmptyMedia>
        <EmptyTitle>{t("loadFailed")}</EmptyTitle>
        <EmptyDescription>{error}</EmptyDescription>
      </EmptyHeader>
      <EmptyContent>
        <Button variant="outline" onClick={onRetry}>
          <RefreshCw /> {t("retry")}
        </Button>
      </EmptyContent>
    </Empty>
  );
}

interface SaveBarProps {
  total: number;
  /** The last save went through and nothing changed since. */
  saved: boolean;
  restarting: boolean;
  error?: string;
  invalid: boolean;
  onReset: () => void;
  onSave: () => void;
  onReload: () => void;
}

/** Sticks to the bottom while there are unsaved changes; otherwise reports the last save. */
export function SaveBar({ total, saved, restarting, error, invalid, onReset, onSave, onReload }: SaveBarProps) {
  const t = useTranslations("properties");
  if (total === 0) {
    if (!saved && !restarting) return null;
    return (
      <p role="status" className="flex items-center gap-2 text-sm text-link">
        {restarting ? <RefreshCw className="size-4 animate-spin motion-reduce:animate-none" /> : <Check className="size-4" />}
        {restarting ? t("restarting") : t("saved")}
      </p>
    );
  }
  return (
    <div className="sticky bottom-4 z-20 flex flex-col gap-2 rounded-2xl border bg-popover/95 p-3 shadow-lg backdrop-blur @xl:flex-row @xl:items-center @xl:rounded-full @xl:py-2 @xl:pr-2 @xl:pl-5">
      <div className="flex min-w-0 flex-1 items-center gap-2 text-sm">
        <TriangleAlert className="size-4 shrink-0 text-chart-4" aria-hidden="true" />
        <span role="status" className="font-medium">{t("unsaved", { count: total })}</span>
        {invalid && <span className="truncate text-danger">{t("fixErrors")}</span>}
      </div>
      {error && (
        <div className="flex items-center gap-2 text-sm text-danger @xl:max-w-sm" role="alert">
          <span className="line-clamp-2">{error}</span>
          <Button size="sm" variant="ghost" onClick={onReload}>
            {t("reload")}
          </Button>
        </div>
      )}
      <div className="flex flex-wrap gap-2">
        <Button size="sm" variant="ghost" className="flex-1 @xl:flex-none" onClick={onReset}>
          <RotateCcw /> {t("reset")}
        </Button>
        <Button size="sm" className="flex-1 @xl:flex-none @xl:rounded-full" onClick={onSave}>
          <Save /> {t("save")}
        </Button>
      </div>
    </div>
  );
}
