import type { PlayersView } from "@volt/api";
import { Database, Globe, Radio, Tag, Timer, Users } from "lucide-react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import type { RunLabel } from "@/components/servers/run-badge";
import { cn } from "@/lib/utils";

import { formatUptime } from "./format";
import type { Roster } from "./players";
import { RailFact, TONE_TEXT, type Tone } from "./rail-fact";
import { RailPlayers } from "./rail-players";
import { useNow } from "./use-now";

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
  const now = useNow();
  const running = status === "online";
  const age = now !== null && contactAt ? Math.max(0, Math.round((now - contactAt) / 1000)) : null;
  const fresh = freshnessTone(age);
  const share = buffered / limit;

  const online = running ? (players?.online ?? roster.names.length) : null;
  const max = players?.max ?? roster.max;

  return (
    <aside aria-label={t("label")} className="flex min-h-0 min-w-0 flex-col gap-3.5 @max-4xl:order-1">
      <dl className="flex shrink-0 gap-2 @max-4xl:overflow-x-auto @max-4xl:[scrollbar-width:none] @4xl:flex-col @4xl:gap-0.5 @4xl:rounded-2xl @4xl:border @4xl:bg-card @4xl:px-4 @4xl:py-2.5">
        <RailFact icon={Globe} label={t("address")}>
          <span className="min-w-0 truncate font-mono text-xs" title={address ?? undefined}>
            {address ?? t("unavailable")}
          </span>
          {address && <CopyButton text={address} label={t("copy")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="-mr-1.5 size-6" />}
        </RailFact>
        <div className="shrink-0 @4xl:hidden">
          <RailFact icon={Users} label={t("players")}>
            <span className="tabular-nums">{online === null ? "—" : max ? `${online} / ${max}` : online}</span>
          </RailFact>
        </div>
        <RailFact icon={Timer} label={t("uptime")}>
          <span className="tabular-nums">{running && onlineSince && now !== null ? formatUptime(now - onlineSince) : "—"}</span>
        </RailFact>
        <RailFact icon={Tag} label={t("version")}>
          <span className="truncate">{version || "—"}</span>
        </RailFact>
        <RailFact icon={Radio} label={t("freshness")}>
          <span className={cn("flex items-center gap-2 tabular-nums", TONE_TEXT[fresh])}>
            <span className="relative flex size-2" aria-hidden="true">
              {fresh === "good" && (
                <span className="absolute inline-flex size-full animate-ping rounded-full bg-link opacity-60 motion-reduce:animate-none" />
              )}
              <span className="relative inline-flex size-2 rounded-full bg-current" />
            </span>
            {age === null ? "—" : t("secondsAgo", { seconds: age })}
          </span>
        </RailFact>
        <RailFact icon={Database} label={t("buffered")}>
          <span className={cn("tabular-nums", share >= 0.8 && TONE_TEXT[bufferTone(share)])}>
            {t("bufferedValue", { count: buffered, limit })}
          </span>
        </RailFact>
      </dl>
      {running && <RailPlayers roster={roster} reported={players} onCommand={onCommand} />}
    </aside>
  );
}
