import { Check, FileWarning, RefreshCw, RotateCcw, Save } from "lucide-react";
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
      <div className="grid min-h-0 flex-1 content-start gap-4 @4xl:grid-cols-[13rem_minmax(0,1fr)]" aria-busy="true" aria-label={t("loading")}>
        <Skeleton className="h-12 rounded-xl @4xl:h-80 @4xl:rounded-2xl" />
        <div className="grid content-start gap-3.5">
          <Skeleton className="h-64 rounded-2xl" />
          <div className="grid gap-3.5 @4xl:grid-cols-2">
            <Skeleton className="h-52 rounded-2xl" />
            <Skeleton className="h-52 rounded-2xl" />
          </div>
        </div>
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

/** Rises while there are unsaved changes; otherwise reports the last save. */
export function SaveBar({ total, saved, restarting, error, invalid, onReset, onSave, onReload }: SaveBarProps) {
  const t = useTranslations("properties");
  if (total === 0) {
    if (!saved && !restarting) return null;
    return (
      <p role="status" className="flex shrink-0 items-center gap-2 text-sm text-link">
        {restarting ? <RefreshCw className="size-4 animate-spin motion-reduce:animate-none" /> : <Check className="size-4" />}
        {restarting ? t("restarting") : t("saved")}
      </p>
    );
  }
  return (
    <div className="flex shrink-0 animate-in flex-wrap items-center gap-x-4 gap-y-2 rounded-2xl border border-primary/40 bg-popover/95 py-2 pr-2 pl-4 shadow-lg backdrop-blur duration-300 slide-in-from-bottom-4 fade-in motion-reduce:animate-none max-md:sticky max-md:bottom-[calc(var(--dock)+0.5rem)] max-md:z-20">
      <span role="status" className="text-sm font-medium tabular-nums">
        {t("unsaved", { count: total })}
      </span>
      {invalid && <span className="text-sm text-danger">{t("fixErrors")}</span>}
      {error && (
        <span className="flex min-w-0 flex-1 basis-64 items-center gap-2 text-sm text-danger" role="alert">
          <span className="line-clamp-2">{error}</span>
          <Button size="sm" variant="ghost" onClick={onReload}>
            {t("reload")}
          </Button>
        </span>
      )}
      <span className="ml-auto flex gap-2">
        <Button size="sm" variant="ghost" onClick={onReset}>
          <RotateCcw /> <span className="max-sm:sr-only">{t("reset")}</span>
        </Button>
        <Button size="sm" onClick={onSave}>
          <Save /> {t("save")}
        </Button>
      </span>
    </div>
  );
}
