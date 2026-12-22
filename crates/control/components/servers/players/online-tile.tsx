import type { CountGap, PlayerListsView, PlayerSource, PlayersView } from "@volt/api";
import { Moon, Users } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { Ticker } from "@/components/motion/ticker";
import { listed } from "@/components/servers/players/listed";
import { OnlinePlayer, type PlayerActions } from "@/components/servers/players/online-player";
import { isTransitional, type RunLabel } from "@/components/servers/run-badge";
import { SleepCountdown } from "@/components/servers/sleep-countdown";
import { Progress } from "@/components/ui/progress";

interface OnlineTileProps {
  players?: PlayersView | null;
  label: RunLabel;
  source?: PlayerSource | null;
  gap?: CountGap | null;
  lists?: PlayerListsView;
  /** Present when the viewer may run console commands on a running Minecraft server. */
  actions?: PlayerActions;
}

/** The id one of the lists has for a player who is online; it finds the skin without a search by name. */
const idOf = (lists: PlayerListsView | undefined, name: string) =>
  [...(lists?.whitelist ?? []), ...(lists?.operators ?? [])].find((entry) => entry.name.toLowerCase() === name.toLowerCase())?.id;

/** How many play now, their names when the game gives them, and why there is no count when there is none. */
export function OnlineTile({ players, label, source, gap, lists, actions }: OnlineTileProps) {
  const t = useTranslations("servers.players");
  const tIdle = useTranslations("servers.idle");
  const title = { title: t("online"), icon: Users, className: "@4xl:min-h-0" };
  if (!players) {
    const stopped = label === "machineOffline" || label === "noMachine" ? label : "offline";
    const waiting = isTransitional(label) ? t("busy") : t(stopped);
    return (
      <BentoTile {...title}>
        <Quiet>{label === "online" ? t(`gap.${gap ?? "no-answer"}`) : waiting}</Quiet>
      </BentoTile>
    );
  }
  const { online, max, names } = players;
  return (
    <BentoTile {...title}>
      <div className="grid gap-2.5">
        <p className="text-4xl font-semibold tracking-tight tabular-nums">
          <Ticker value={String(online)} />
          {max ? <span className="text-lg font-normal text-muted-foreground"> / {max}</span> : null}
        </p>
        {max ? <Progress value={Math.min(100, (online / max) * 100)} aria-label={tIdle("players")} /> : null}
        <SleepCountdown sleepsAt={players.sleepsAt} />
      </div>
      {online === 0 && <Quiet>{t("nobody")}</Quiet>}
      {online > 0 && names.length === 0 && <Quiet>{t(source === "minecraft" ? "hidden" : "unnamed")}</Quiet>}
      {names.length > 0 && (
        <ul className="-mr-2 grid min-h-0 flex-1 content-start gap-2.5 overflow-y-auto overscroll-contain pr-2 @md:grid-cols-2 @3xl:grid-cols-3 @5xl:grid-cols-4">
          {names.map((name) => (
            <OnlinePlayer
              key={name}
              name={name}
              id={idOf(lists, name)}
              operator={listed(lists?.operators, name)}
              whitelisted={listed(lists?.whitelist, name)}
              actions={actions}
            />
          ))}
        </ul>
      )}
      {names.length > 0 && names.length < online && (
        <p className="text-xs text-muted-foreground">{t("some", { shown: names.length, online })}</p>
      )}
    </BentoTile>
  );
}

/** Why nobody is shown, in the middle of the tile. */
function Quiet({ children }: { children: ReactNode }) {
  return (
    <div className="grid flex-1 place-content-center justify-items-center gap-3 py-8 text-center">
      <span className="grid size-12 place-items-center rounded-2xl bg-muted text-muted-foreground">
        <Moon className="size-5" aria-hidden="true" />
      </span>
      <p className="max-w-xs text-sm leading-relaxed text-muted-foreground">{children}</p>
    </div>
  );
}
