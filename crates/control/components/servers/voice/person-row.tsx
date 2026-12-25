import type { VoiceChannel, VoiceGroup, VoicePerson } from "@volt/api";
import { Clock, HeadphoneOff, MicOff, MoreHorizontal } from "lucide-react";
import { useTranslations } from "use-intl";

import type { VoiceDialog } from "@/components/servers/voice/dialogs";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { cn } from "@/lib/utils";

/** The type a dragged person has, so a channel takes nothing else. */
export const PERSON = "application/x-demand-person";

/** A person as they were when the drag began, whoever has their session since. */
export type Dragged = Pick<VoicePerson, "id" | "who" | "name" | "channel">;

export interface PersonActions {
  /** Present for who may change groups. */
  onGroup?: (person: VoicePerson, group: number, member: boolean) => void;
  /** These two for who may manage people. */
  onMove?: (person: Dragged, channel: number) => void;
  onOpen?: (dialog: VoiceDialog) => void;
}

interface PersonRowProps {
  person: VoicePerson;
  channels: VoiceChannel[];
  groups: VoiceGroup[];
  /** Present when the viewer may do something with people. */
  actions?: PersonActions;
}

/** A steady colour for a person's circle. */
const hueOf = (name: string) => [...name].reduce((sum, char) => (sum * 31 + (char.codePointAt(0) ?? 0)) % 360, 7);

/** Someone in a channel: what their sound is doing, their groups and what can be done with them. */
export function PersonRow({ person, channels, groups, actions }: PersonRowProps) {
  const t = useTranslations("voice");
  const Sound = person.deaf ? HeadphoneOff : person.muted ? MicOff : null;
  const { onMove, onOpen, onGroup } = actions ?? {};
  const own = groups.filter((group) => person.groups.includes(group.id));
  return (
    <li
      draggable={onMove !== undefined}
      onDragStart={(event) => {
        const { id, who, name, channel } = person;
        event.dataTransfer.setData(PERSON, JSON.stringify({ id, who, name, channel } satisfies Dragged));
        event.dataTransfer.effectAllowed = "move";
      }}
      className={cn("flex min-h-10 min-w-0 items-center gap-2.5 rounded-lg py-1 pr-1 pl-2 hover:bg-muted/50", onMove && "cursor-grab active:cursor-grabbing")}
    >
      <span
        aria-hidden="true"
        className={cn("grid size-7 shrink-0 place-items-center rounded-full text-xs font-semibold text-white uppercase", (person.away || person.deaf) && "opacity-60")}
        style={{ background: `oklch(0.5 0.13 ${hueOf(person.name)})` }}
      >
        {[...person.name][0]}
      </span>
      <span className="min-w-0 truncate text-sm font-medium">{person.name}</span>
      {own.map((group) => (
        <span key={group.id} className="hidden shrink-0 rounded-md border px-1.5 text-xs text-muted-foreground @lg:inline">
          {group.name}
        </span>
      ))}
      <span className="ml-auto flex shrink-0 items-center gap-1.5 text-muted-foreground">
        {person.away && <Clock className="size-4" role="img" aria-label={t("away")} />}
        {Sound && <Sound className="size-4" role="img" aria-label={t(person.deaf ? "deaf" : "muted")} />}
        {actions && (
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="ghost" size="icon" className="size-8" aria-label={t("menu.person", { name: person.name })}>
                <MoreHorizontal />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-52">
              {onOpen && <DropdownMenuItem onSelect={() => onOpen({ kind: "message", person })}>{t("menu.message")}</DropdownMenuItem>}
              {onMove && (
                <DropdownMenuSub>
                  <DropdownMenuSubTrigger>{t("menu.move")}</DropdownMenuSubTrigger>
                  <DropdownMenuSubContent className="max-h-80 max-w-64 overflow-y-auto">
                    {channels
                      .filter((channel) => channel.divider == null)
                      .map((channel) => (
                        <DropdownMenuItem key={channel.id} disabled={channel.id === person.channel} onSelect={() => onMove(person, channel.id)}>
                          <span className="truncate">{channel.name}</span>
                        </DropdownMenuItem>
                      ))}
                  </DropdownMenuSubContent>
                </DropdownMenuSub>
              )}
              {onGroup && groups.length > 0 && (
                <DropdownMenuSub>
                  <DropdownMenuSubTrigger>{t("menu.groups")}</DropdownMenuSubTrigger>
                  <DropdownMenuSubContent>
                    {groups.map((group) => (
                      <DropdownMenuCheckboxItem key={group.id} checked={person.groups.includes(group.id)} onCheckedChange={(member) => onGroup(person, group.id, member)}>
                        {group.name}
                      </DropdownMenuCheckboxItem>
                    ))}
                  </DropdownMenuSubContent>
                </DropdownMenuSub>
              )}
              {onOpen && (
                <>
                  <DropdownMenuSeparator />
                  <DropdownMenuItem onSelect={() => onOpen({ kind: "kick", person })}>{t("menu.kick")}</DropdownMenuItem>
                  <DropdownMenuItem variant="destructive" onSelect={() => onOpen({ kind: "ban", person })}>
                    {t("menu.ban")}
                  </DropdownMenuItem>
                </>
              )}
            </DropdownMenuContent>
          </DropdownMenu>
        )}
      </span>
    </li>
  );
}
