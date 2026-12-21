import type { Activity, CrashPanel, LibraryPanel, OnDemandPanel, ServerView } from "@volt/api";
import { Check, CircleAlert, LoaderCircle } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { useStartHint } from "@/components/libraries/use-start-hint";
import { useNow } from "@/components/servers/console/use-now";
import { CrashNotice, crashNews, RestartedNotice } from "@/components/servers/overview/crash-notice";
import { isTransitional, runLabel, type RunLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/** Seconds as `2:05`. */
function clock(ms: number): string {
  const seconds = Math.max(0, Math.round(ms / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

/** The stages of a wake or release under way, with the time each one takes. */
function Stages({ activity }: { activity: Activity }) {
  const t = useTranslations("servers.onDemand.stage");
  const now = useNow(1_000);
  return (
    <ol className="flex flex-wrap gap-x-5 gap-y-2 text-sm">
      {activity.stages.map((stage) => {
        const end = stage.endedAt ?? now;
        return (
          <li key={`${stage.stage}-${stage.startedAt}`} className={cn("flex items-center gap-2", stage.endedAt && "text-muted-foreground")}>
            {stage.endedAt ? (
              <Check className="size-4 text-link" aria-hidden="true" />
            ) : (
              <LoaderCircle className="size-4 animate-spin text-link motion-reduce:animate-none" aria-hidden="true" />
            )}
            <span className="font-medium">{t(stage.stage)}</span>
            {end !== null && <span className="text-muted-foreground tabular-nums">{clock(end - stage.startedAt)}</span>}
          </li>
        );
      })}
    </ol>
  );
}

/** What the state of the server needs said: why it cannot start, what failed, or how far a start is. */
function useSentence(server: ServerView, label: RunLabel, machine: string): string | null {
  const t = useTranslations("servers.detail");
  if (label === "noMachine") return t("noMachineText");
  if (label === "machineOffline") return t("machineOfflineText", { machine });
  if (label === "failed") return server.run?.detail ? t("failedText", { detail: server.run.detail }) : null;
  if (label === "installing") return t("firstStart");
  return null;
}

interface NoticeProps {
  server: ServerView;
  panel: OnDemandPanel;
  crashes: CrashPanel;
  /** The name of the server's machine. */
  machine: string;
  library?: LibraryPanel | null;
}

/** One line above the overview for what needs attention; nothing while all is well. */
export function OverviewNotice({ server, panel, crashes, machine, library }: NoticeProps) {
  const t = useTranslations("servers.detail");
  const tCrash = useTranslations("servers.crash");
  const label = runLabel(server);
  const crash = crashNews(server, crashes);
  const running = panel.activity && !panel.activity.finishedAt && !panel.activity.error ? panel.activity : null;
  const up = label === "online" || isTransitional(label);
  const hintOf = useStartHint();
  const hint = library ? hintOf(server.name, library.start, library.swap, up) : null;
  const sentence = useSentence(server, label, machine) ?? hint?.text ?? panel.activity?.error ?? null;
  if (!running && !sentence && !crash) return null;
  let action: ReactNode = null;
  if (label === "noMachine" && server.capabilities.includes("server.settings")) {
    action = (
      <Button asChild size="sm">
        <Link href={`/servers/${server.id}/settings`}>{t("placeIt")}</Link>
      </Button>
    );
  }
  const bad = !running && (label === "failed" || hint?.tone === "danger" || (!crash && Boolean(panel.activity?.error)));
  return (
    <div
      role="status"
      data-reveal
      className={cn(
        "flex shrink-0 flex-wrap items-center gap-x-4 gap-y-3 rounded-2xl border px-4 py-3 text-sm @xl:px-5",
        bad ? "border-destructive bg-destructive/10" : running ? "border-primary/40 bg-primary/10" : "bg-card",
      )}
    >
      {running ? (
        <Stages activity={running} />
      ) : crash ? (
        <>
          <CircleAlert className={cn("size-4 shrink-0 @max-xl:hidden", crash === "failed" ? "self-start text-danger" : "text-muted-foreground")} aria-hidden="true" />
          {crash === "failed" ? <CrashNotice server={server} panel={crashes} /> : <RestartedNotice server={server} panel={crashes} />}
        </>
      ) : (
        <>
          <CircleAlert className={cn("size-4 shrink-0", bad ? "text-danger" : "text-muted-foreground")} aria-hidden="true" />
          <div className="grid min-w-0 flex-1 gap-1">
            <p className="line-clamp-3 break-words">{sentence}</p>
            {label === "failed" && crashes.agentOutdated && <p className="text-muted-foreground">{tCrash("outdated")}</p>}
          </div>
        </>
      )}
      {action}
    </div>
  );
}
