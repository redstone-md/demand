import type { ManagePlayer } from "@volt/api";
import { Ban, Crown, DoorOpen, ListPlus, MoreHorizontal, ShieldMinus, ShieldPlus } from "lucide-react";
import { useTranslations } from "use-intl";

import { PlayerHead } from "@/components/servers/players/player-head";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

export interface PlayerActions {
  pending: boolean;
  manage: (change: Omit<ManagePlayer, "id">) => Promise<boolean>;
  onBan: (name: string) => void;
}

interface OnlinePlayerProps {
  name: string;
  id?: string | null;
  operator: boolean;
  whitelisted: boolean;
  actions?: PlayerActions;
}

/** A player in the game now: their head in the round, watching the pointer, and what can be done with them. */
export function OnlinePlayer({ name, id, operator, whitelisted, actions }: OnlinePlayerProps) {
  const t = useTranslations("servers.players");
  return (
    <li className="flex min-w-0 animate-in items-center gap-3.5 rounded-xl border bg-background/40 p-3 duration-300 fade-in zoom-in-95 motion-reduce:animate-none">
      <PlayerHead name={name} id={id} size={48} look="always" />
      <span className="min-w-0 flex-1">
        <span className="block truncate text-sm font-semibold" title={name}>
          {name}
        </span>
        {operator && (
          <span className="flex items-center gap-1 text-xs text-warning">
            <Crown className="size-3" aria-hidden="true" /> {t("operator")}
          </span>
        )}
      </span>
      {actions && <PlayerMenu name={name} operator={operator} whitelisted={whitelisted} actions={actions} />}
    </li>
  );
}

function PlayerMenu({ name, operator, whitelisted, actions }: { name: string; operator: boolean; whitelisted: boolean; actions: PlayerActions }) {
  const t = useTranslations("servers.players");
  const { manage, onBan, pending } = actions;
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon" className="shrink-0" disabled={pending} aria-label={t("actions", { name })}>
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
