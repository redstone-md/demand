import { Users } from "lucide-react";
import { useTranslations } from "use-intl";

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

import { PlayerHead } from "./player-head";
import type { Roster } from "./players";
import { Meter, RailCard, type Tone } from "./rail-card";

const fullness = (share: number): Tone => (share >= 0.9 ? "bad" : share >= 0.7 ? "warn" : "good");

interface PlayersCardProps {
  roster: Roster;
  running: boolean;
  /** Puts a command in the field for the reader to check and send. */
  onCommand: (command: string) => void;
}

/** Players online with a meter when the maximum is known; opens a list with quick actions per player. */
export function PlayersCard({ roster, running, onCommand }: PlayersCardProps) {
  const t = useTranslations("servers.console.rail");
  if (!running) {
    return (
      <RailCard icon={Users} label={t("players")}>
        —
      </RailCard>
    );
  }
  const online = roster.names.length;
  const actions = [
    { key: "message", command: (name: string) => `msg ${name} ` },
    { key: "kick", command: (name: string) => `kick ${name}` },
    { key: "op", command: (name: string) => `op ${name}` },
  ] as const;
  return (
    <RailCard icon={Users} label={t("players")}>
      <DropdownMenu>
        <DropdownMenuTrigger className="-mx-1 w-[calc(100%+0.5rem)] rounded-md px-1 text-left tabular-nums hover:bg-accent/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none">
          {roster.max ? `${online} / ${roster.max}` : online}
          <span className="sr-only">, {t("playersLabel")}</span>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" className="w-56">
          <DropdownMenuLabel>{t("playersLabel")}</DropdownMenuLabel>
          <DropdownMenuSeparator />
          {online === 0 ? (
            <p className="px-2 py-1.5 text-sm text-muted-foreground">{t("nobody")}</p>
          ) : (
            roster.names.map((name) => (
              <DropdownMenuSub key={name}>
                <DropdownMenuSubTrigger className="gap-2">
                  <PlayerHead name={name} />
                  {name}
                </DropdownMenuSubTrigger>
                <DropdownMenuSubContent>
                  {actions.map((action) => (
                    <DropdownMenuItem key={action.key} onSelect={() => onCommand(action.command(name))}>
                      {t(action.key)}
                    </DropdownMenuItem>
                  ))}
                </DropdownMenuSubContent>
              </DropdownMenuSub>
            ))
          )}
          <DropdownMenuSeparator />
          <p className="px-2 py-1 text-xs text-muted-foreground">{t("playersHint")}</p>
        </DropdownMenuContent>
      </DropdownMenu>
      {roster.max ? (
        <Meter value={online / roster.max} tone={fullness(online / roster.max)} label={t("playersLabel")} />
      ) : null}
    </RailCard>
  );
}
