import type { PlayersView } from "@volt/api";
import { Activity, Database, Globe, Radio, Tag, Timer } from "lucide-react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import type { RunLabel } from "@/components/servers/run-badge";
import { cn } from "@/lib/utils";

import { formatUptime } from "./format";
import type { Roster } from "./players";
import { PlayersCard } from "./players-card";
import { Meter, RailCard, TONE_TEXT, type Tone } from "./rail-card";
import { useNow } from "./use-now";

const STATUS_TONE: Record<RunLabel, Tone> = {
  online: "good",
  waking: "warn",
  installing: "warn",
  starting: "warn",
  stopping: "warn",
  offline: "bad",
  failed: "bad",
  noMachine: "muted",
  machineOffline: "muted",
};

const freshnessTone = (seconds: number | null): Tone =>
  seconds === null ? "muted" : seconds < 15 ? "good" : seconds < 45 ? "warn" : "bad";

const bufferTone = (share: number): Tone => (share >= 1 ? "bad" : share >= 0.8 ? "warn" : "info");

interface ConsoleRailProps {
  /** `host:port`; `null` while the server has no machine. */
  address: string | null;
  version: string | null;
  status: RunLabel;
  roster: Roster;
  /** The agent's count, preferred over what the console shows. */
  players?: PlayersView | null;
  onlineSince?: number | null;
  contactAt?: number | null;
  buffered: number;
  limit: number;
  onCommand: (command: string) => void;
}

/** The facts beside the console: where to connect, what runs, who plays, and how fresh it all is. */
export function ConsoleRail(props: ConsoleRailProps) {
  const { address, version, status, roster, players, onlineSince, contactAt, buffered, limit, onCommand } = props;
  const t = useTranslations("servers.console.rail");
  const tRun = useTranslations("servers.run");
  const now = useNow();
  const running = status === "online";
  const age = now !== null && contactAt ? Math.max(0, Math.round((now - contactAt) / 1000)) : null;
  const fresh = freshnessTone(age);
  const share = buffered / limit;

  return (
    <aside aria-label={t("label")} className="grid content-start gap-3 @max-4xl:grid-cols-2 @max-xl:grid-cols-1">
      <RailCard
        icon={Globe}
        label={t("address")}
        action={
          address && (
            <CopyButton text={address} label={t("copy")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="size-7" />
          )
        }
      >
        <span className="block truncate font-mono text-[13px]" title={address ?? undefined}>
          {address ?? t("unavailable")}
        </span>
      </RailCard>
      <RailCard icon={Tag} label={t("version")}>
        <span className="block truncate">{version || "—"}</span>
      </RailCard>
      <PlayersCard roster={roster} reported={players} running={running} onCommand={onCommand} />
      <RailCard icon={Activity} label={t("status")}>
        <span className={TONE_TEXT[STATUS_TONE[status]]}>{tRun(status)}</span>
      </RailCard>
      <RailCard icon={Timer} label={t("uptime")}>
        <span className="tabular-nums">{running && onlineSince && now !== null ? formatUptime(now - onlineSince) : "—"}</span>
      </RailCard>
      <RailCard icon={Radio} label={t("freshness")}>
        <span className={cn("flex items-center gap-2 tabular-nums", TONE_TEXT[fresh])}>
          <span className="relative flex size-2" aria-hidden="true">
            {fresh === "good" && (
              <span className="absolute inline-flex size-full animate-ping rounded-full bg-link opacity-60 motion-reduce:animate-none" />
            )}
            <span className={cn("relative inline-flex size-2 rounded-full bg-current")} />
          </span>
          {age === null ? "—" : t("secondsAgo", { seconds: age })}
        </span>
      </RailCard>
      <RailCard icon={Database} label={t("buffered")}>
        <span className={cn("tabular-nums", share >= 0.8 && TONE_TEXT[bufferTone(share)])}>
          {t("bufferedValue", { count: buffered, limit })}
        </span>
        <Meter value={share} tone={bufferTone(share)} label={t("buffered")} />
      </RailCard>
    </aside>
  );
}
