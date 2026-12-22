import { CloudOff, RefreshCw, Sprout } from "lucide-react";
import { useTranslations } from "use-intl";

import type { RunLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

interface SavesUnavailableProps {
  label: RunLabel;
  /** The server never ran, so it has no files. */
  unstarted: boolean;
  error?: string;
  loading: boolean;
  onRetry: () => Promise<void>;
}

/** Shown while nobody can read the saves: the machine is away, or its agent answered with an error. */
export function SavesUnavailable({ label, unstarted, error, loading, onRetry }: SavesUnavailableProps) {
  const t = useTranslations("saves");
  const away = label === "noMachine" || label === "machineOffline";
  const title = label === "machineOffline" ? t("offline.title") : unstarted ? t("unstarted.title") : t("failed");
  const text = label === "noMachine" ? t("offline.noMachine") : away ? t("offline.text") : unstarted ? t("unstarted.text") : error;
  return (
    <Empty className="rounded-2xl border border-solid bg-card py-14">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          {unstarted && !away ? <Sprout /> : <CloudOff />}
        </EmptyMedia>
        <EmptyTitle>{title}</EmptyTitle>
        <EmptyDescription>{text}</EmptyDescription>
      </EmptyHeader>
      {!away && (
        <EmptyContent>
          <Button variant="outline" size="sm" disabled={loading} onClick={() => void onRetry()}>
            <RefreshCw className={loading ? "animate-spin motion-reduce:animate-none" : undefined} /> {t("actions.retry")}
          </Button>
        </EmptyContent>
      )}
    </Empty>
  );
}
