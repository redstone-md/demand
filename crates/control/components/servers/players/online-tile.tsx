import type { CountGap, ManagePlayer, PlayerListsView, PlayerSource, PlayersView } from "@volt/api";
import { Ban, DoorOpen, ListPlus, MoreHorizontal, ShieldMinus, ShieldPlus, Users } from "lucide-react";
import { useTranslations } from "use-intl";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { PlayerHead } from "@/components/servers/console/player-head";
import { listed } from "@/components/servers/players/listed";
import { isTransitional, type RunLabel } from "@/components/servers/run-badge";
import { SleepCountdown } from "@/components/servers/sleep-countdown";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Progress } from "@/components/ui/progress";

interface Actions {
  pending: boolean;
  manage: (change: Omit<ManagePlayer, "id">) => Promise<boolean>;
  onBan: (name: string) => void;
}

interface OnlineTileProps {
  players?: PlayersView | null;
  label: RunLabel;
  source?: PlayerSource | null;
  gap?: CountGap | null;
  lists?: PlayerListsView;
  /** Present when the viewer may run console commands on a running Minecraft server. */
  actions?: Actions;
}

/** How many play now, their names when the game gives them, and why there is no count when there is none. */
export function OnlineTile({ players, label, source, gap, lists, actions }: OnlineTileProps) {
  const t = useTranslations("servers.players");
  const tIdle = useTranslations("servers.idle");
  if (!players) {
    const stopped = label === "machineOffline" || label === "noMachine" ? label : "offline";
    const waiting = isTransitional(label) ? t("busy") : t(stopped);
    const reason = label === "online" ? t(`gap.${gap ?? "no-answer"}`) : waiting;
    return (
      <BentoTile title={t("online")} icon={Users}>
        <TileEmpty>{reason}</TileEmpty>
      </BentoTile>
    );
  }
  const { online, max, names } = players;
  return (
    <BentoTile title={t("online")} icon={Users}>
      <div className="grid gap-2">
        <p className="text-3xl font-semibold tabular-nums">
          {online}
          {max ? <span className="text-lg font-normal text-muted-foreground"> / {max}</span> : null}
        </p>
        {max ? <Progress value={Math.min(100, (online / max) * 100)} aria-label={tIdle("players")} /> : null}
        <SleepCountdown sleepsAt={players.sleepsAt} />
      </div>
      {online === 0 && <TileEmpty>{t("nobody")}</TileEmpty>}
      {online > 0 && names.length === 0 && <TileEmpty>{t(source === "minecraft" ? "hidden" : "unnamed")}</TileEmpty>}
      {names.length > 0 && (
        <ul className="divide-y">
          {names.map((name) => {
            const operator = listed(lists?.operators, name);
            return (
              <li key={name} className="flex min-h-12 items-center gap-3 py-1.5">
                <PlayerHead name={name} className="size-7 rounded-md text-sm" />
                <span className="min-w-0 truncate text-sm font-medium" title={name}>
                  {name}
                </span>
                {operator && <Badge variant="secondary">{t("operator")}</Badge>}
                {actions && (
                  <PlayerMenu
                    name={name}
                    operator={operator}
                    whitelisted={listed(lists?.whitelist, name)}
                    actions={actions}
                  />
                )}
              </li>
            );
          })}
        </ul>
      )}
      {names.length > 0 && names.length < online && (
        <p className="text-xs text-muted-foreground">{t("some", { shown: names.length, online })}</p>
      )}
    </BentoTile>
  );
}

function PlayerMenu(props: { name: string; operator: boolean; whitelisted: boolean; actions: Actions }) {
  const { name, operator, whitelisted, actions } = props;
  const t = useTranslations("servers.players");
  const { manage, onBan, pending } = actions;
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon" className="ml-auto shrink-0" disabled={pending} aria-label={t("actions", { name })}>
          <MoreHorizontal aria-hidden="true" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem onSelect={() => void manage({ action: "kick", name })}>
          <DoorOpen aria-hidden="true" /> {t("kick")}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => void manage({ action: operator ? "remove" : "add", list: "operators", name })}>
          {operator ? <ShieldMinus aria-hidden="true" /> : <ShieldPlus aria-hidden="true" />}
          {operator ? t("deop") : t("op")}
        </DropdownMenuItem>
        {!whitelisted && (
          <DropdownMenuItem onSelect={() => void manage({ action: "add", list: "whitelist", name })}>
            <ListPlus aria-hidden="true" /> {t("allow")}
          </DropdownMenuItem>
        )}
        <DropdownMenuSeparator />
        <DropdownMenuItem variant="destructive" onSelect={() => onBan(name)}>
          <Ban aria-hidden="true" /> {t("ban")}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
