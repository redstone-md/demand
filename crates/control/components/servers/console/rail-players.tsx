import type { PlayersView } from "@volt/api";
import { EllipsisVertical, Users } from "lucide-react";
import { useTranslations } from "use-intl";

import { PlayerHead } from "@/components/servers/players/player-head";
import { SleepCountdown } from "@/components/servers/sleep-countdown";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";

import type { Roster } from "./players";

interface RailPlayersProps {
  roster: Roster;
  /** The agent's count; its names may be a sample, so the console's names fill in when it lists none. */
  reported?: PlayersView | null;
  /** Puts a command in the field for the reader to check and send. */
  onCommand: (command: string) => void;
}

const ACTIONS = [
  { key: "message", command: (name: string) => `msg ${name} ` },
  { key: "kick", command: (name: string) => `kick ${name}` },
  { key: "op", command: (name: string) => `op ${name}` },
] as const;

/** Who plays now, each with quick commands; the list scrolls by itself. */
export function RailPlayers({ roster, reported, onCommand }: RailPlayersProps) {
  const t = useTranslations("servers.console.rail");
  // The game lists only a sample of names, so the console roster fills in the rest.
  const names = [...new Set([...(reported?.names ?? []), ...roster.names])];
  const online = reported?.online ?? names.length;
  const max = reported?.max ?? roster.max;
  return (
    <section aria-label={t("playersLabel")} className="flex min-h-0 flex-1 flex-col rounded-2xl border bg-card @max-4xl:hidden">
      <header className="flex items-center justify-between gap-2 border-b px-4 py-3">
        <h3 className="flex items-center gap-2 text-sm font-semibold">
          <Users className="size-4 text-muted-foreground" aria-hidden="true" />
          {t("players")}
        </h3>
        <span className="text-sm font-medium tabular-nums">{max ? `${online} / ${max}` : online}</span>
      </header>
      {names.length === 0 ? (
        <div className="grid flex-1 content-center gap-1 px-4 py-6 text-center text-sm text-muted-foreground">
          <p>{online > 0 ? t("unnamed") : t("nobody")}</p>
          <SleepCountdown sleepsAt={reported?.sleepsAt} />
        </div>
      ) : (
        <ul className="min-h-0 flex-1 overflow-y-auto overscroll-contain p-2">
          {names.map((name) => (
            <li key={name}>
              <DropdownMenu>
                <DropdownMenuTrigger data-gaze className="group flex w-full items-center gap-2.5 rounded-lg px-2 py-1.5 text-left text-sm transition-colors hover:bg-accent/60 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none data-[state=open]:bg-accent/60">
                  <PlayerHead name={name} size={24} look="hover" />
                  <span className="min-w-0 flex-1 truncate font-medium">{name}</span>
                  <EllipsisVertical className="size-4 shrink-0 text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100 group-data-[state=open]:opacity-100" aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end">
                  {ACTIONS.map((action) => (
                    <DropdownMenuItem key={action.key} onSelect={() => onCommand(action.command(name))}>
                      {t(action.key)}
                    </DropdownMenuItem>
                  ))}
                  <p className="max-w-48 px-2 py-1 text-xs text-muted-foreground">{t("playersHint")}</p>
                </DropdownMenuContent>
              </DropdownMenu>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
