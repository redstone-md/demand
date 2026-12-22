import type { Activity, BridgePanel, CrashPanel, MovingWorld, OnDemandPanel, RoomPanel, ServerView } from "@volt/api";
import { Check, CircleAlert } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { ReclaimedNotice } from "@/components/clouds/reclaimed-notice";
import { useStartHint } from "@/components/room/use-start-hint";
import { useNow } from "@/components/servers/console/use-now";
import { useJoinNotice } from "@/components/servers/join-start";
import { CrashNotice, crashNews, RestartedNotice } from "@/components/servers/overview/crash-notice";
import { isTransitional, runLabel, type RunLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";
import { cn } from "@/lib/utils";

/** Seconds as `2:05`. */
function clock(ms: number): string {
  const seconds = Math.max(0, Math.round(ms / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

/** The stages of a wake or release under way, with the time each one takes. */
function Stages({ activity, moving }: { activity: Activity; moving?: MovingWorld | null }) {
  const t = useTranslations("servers.onDemand");
  const now = useNow(1_000);
  const move = ({ machine, percent }: MovingWorld) => (percent == null ? t("movingTo", { machine }) : t("movingPercent", { machine, percent }));
  return (
    <ol className="flex flex-wrap gap-x-5 gap-y-2 text-sm">
      {activity.stages.map((stage) => {
        const end = stage.endedAt ?? now;
        return (
          <li key={`${stage.stage}-${stage.startedAt}`} className={cn("flex items-center gap-2", stage.endedAt && "text-muted-foreground")}>
            {stage.endedAt ? (
              <Check className="size-4 text-link" aria-hidden="true" />
            ) : (
              <CubeSpinner className="text-link" />
            )}
            <span className="font-medium">{!stage.endedAt && moving && stage.stage === "moving_world" ? move(moving) : t(`stage.${stage.stage}`)}</span>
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
  if (label === "noMachine") return t(server.autoPlaced ? "noPlaceText" : "noMachineText");
  if (label === "machineOffline") return t("machineOfflineText", { machine });
  if (label === "failed") return server.run?.detail ? t("failedText", { detail: server.run.detail }) : null;
  if (label === "installing") return t("firstStart");
  return null;
}

interface NoticeProps {
  server: ServerView;
  panel: OnDemandPanel;
  bridge: BridgePanel;
  crashes: CrashPanel;
  /** The name of the server's machine. */
  machine: string;
  room: RoomPanel;
}

/** One line above the overview for what needs attention; nothing while all is well. */
export function OverviewNotice({ server, panel, bridge, crashes, machine, room }: NoticeProps) {
  const t = useTranslations("servers.detail");
  const tCrash = useTranslations("servers.crash");
  const label = runLabel(server);
  const crash = crashNews(server, crashes);
  const running = panel.activity && !panel.activity.finishedAt && !panel.activity.error ? panel.activity : null;
  const up = label === "online" || isTransitional(label);
  const hintOf = useStartHint();
  const serverText = useServerText();
  const hint = hintOf(server.name, room.hint, up);
  const join = useJoinNotice(server, bridge);
  // An error of an earlier try says nothing once the server runs.
  const failure = up ? null : panel.activity?.error;
  const urgent = useSentence(server, label, machine) ?? hint?.text ?? (failure ? serverText(failure) : null);
  const sentence = urgent ?? join?.text ?? null;
  // Until its next start, unless something newer needs saying.
  if (!running && !up && !crash && panel.reclaimedAt && label !== "failed" && !panel.activity?.error) {
    return <ReclaimedNotice at={panel.reclaimedAt} place="server" />;
  }
  if (!running && !sentence && !crash) return null;
  let action: ReactNode = urgent || running || crash ? null : join?.action;
  if (label === "noMachine" && server.capabilities.includes("server.settings")) {
    action = (
      <Button asChild size="sm">
        {server.autoPlaced ? (
          <Link href="/machines/new">{t("addMachine")}</Link>
        ) : (
          <Link href={`/servers/${server.id}/settings#placement`}>{t("placeIt")}</Link>
        )}
      </Button>
    );
  }
  const bad = !running && (label === "failed" || hint?.tone === "danger" || (!crash && Boolean(failure)));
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
        <Stages activity={running} moving={panel.moving} />
      ) : crash ? (
        <>
          <CircleAlert className={cn("size-4 shrink-0 @max-xl:hidden", crash === "failed" ? "self-start text-danger" : "text-muted-foreground")} aria-hidden="true" />
          {crash === "failed" ? <CrashNotice server={server} panel={crashes} /> : <RestartedNotice server={server} panel={crashes} />}
        </>
      ) : (
        <>
          <CircleAlert className={cn("size-4 shrink-0", bad ? "text-danger" : "text-muted-foreground")} aria-hidden="true" />
          <div className="grid min-w-0 flex-1 basis-60 gap-1">
            <p className="line-clamp-4 break-words">{sentence}</p>
            {label === "failed" && crashes.agentOutdated && <p className="text-muted-foreground">{tCrash("outdated")}</p>}
          </div>
        </>
      )}
      {action}
    </div>
  );
}
