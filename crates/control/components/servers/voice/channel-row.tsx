import type { Step, VoiceChannel } from "@volt/api";
import { Hash, Lock, LogIn, MoreHorizontal, Music } from "lucide-react";
import { useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import type { VoiceDialog } from "@/components/servers/voice/dialogs";
import { iconUrl } from "@/components/servers/voice/looks";
import { PERSON, type Dragged } from "@/components/servers/voice/person-row";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { cn } from "@/lib/utils";

export interface ChannelActions {
  onStep: (channel: VoiceChannel, step: Step) => void;
  onDrop: (person: Dragged, channel: number) => void;
  onOpen: (dialog: VoiceDialog) => void;
}

interface ChannelRowProps {
  channel: VoiceChannel;
  /** How many are in it. */
  count: number;
  /** How deep it is inside other channels. */
  depth: number;
  /** Which neighbours it can trade places with. */
  can: Record<Step, boolean>;
  /** Present when the viewer may manage channels. */
  actions?: ChannelActions;
  /** The people in it. */
  children?: ReactNode;
}

/** A channel over its picture with the people in it, or a heading between channels. */
export function ChannelRow({ channel, count, depth, can, actions, children }: ChannelRowProps) {
  const t = useTranslations("voice");
  const [over, setOver] = useState(false);
  const divider = channel.divider != null;
  const name = channel.divider ?? channel.name;
  const drop = actions && !divider;
  return (
    <li
      className={cn("min-w-0 rounded-xl", over && "bg-primary/10 ring-2 ring-primary")}
      style={{ marginLeft: depth * 20 }}
      onDragOver={(event) => {
        if (!drop || !event.dataTransfer.types.includes(PERSON)) return;
        event.preventDefault();
        setOver(true);
      }}
      onDragLeave={(event) => !event.currentTarget.contains(event.relatedTarget as Node | null) && setOver(false)}
      onDrop={(event) => {
        setOver(false);
        const person = event.dataTransfer.getData(PERSON);
        if (!drop || !person) return;
        event.preventDefault();
        actions.onDrop(JSON.parse(person) as Dragged, channel.id);
      }}
    >
      <div
        className={cn(
          "relative isolate flex min-h-11 min-w-0 items-center gap-2.5 overflow-hidden rounded-xl pr-1 pl-3",
          divider ? "mt-2" : "border bg-muted/30",
          channel.picture && "border-transparent bg-zinc-900 text-white",
        )}
      >
        {channel.picture && <img src={channel.picture} alt="" referrerPolicy="no-referrer" loading="lazy" className={cn("absolute inset-0 -z-10 size-full object-cover", divider ? "object-center opacity-80" : "object-right")} />}
        {divider ? (
          <h3 className={cn("min-w-0 flex-1 truncate text-center text-xs font-semibold tracking-wide", channel.picture ? "drop-shadow" : "text-muted-foreground")}>{name || <hr aria-label={t("line")} />}</h3>
        ) : (
          <>
            {channel.icon ? <img src={iconUrl(channel.icon)} alt="" className="size-5 shrink-0 [image-rendering:pixelated]" /> : <Hash className="size-4 shrink-0 opacity-60" aria-hidden="true" />}
            <h3 className="max-w-full min-w-0 truncate text-sm font-semibold">{name}</h3>
            {channel.topic && <p className="hidden min-w-0 flex-1 truncate text-xs opacity-70 @xl:block">{channel.topic}</p>}
            <span className="ml-auto flex shrink-0 items-center gap-2 text-xs tabular-nums drop-shadow">
              {channel.entry && <LogIn className="size-4 opacity-80" role="img" aria-label={t("entry")} />}
              {channel.music && <Music className="size-4 opacity-80" role="img" aria-label={t("music")} />}
              {channel.locked && <Lock className="size-4 opacity-80" role="img" aria-label={t("locked")} />}
              {channel.limit ? `${count} / ${channel.limit}` : count > 0 ? count : null}
            </span>
          </>
        )}
        {actions ? <ChannelMenu channel={channel} name={name} can={can} actions={actions} /> : <span className="w-1" />}
      </div>
      {count > 0 && <ul className="grid gap-0.5 py-1 pl-4">{children}</ul>}
    </li>
  );
}

function ChannelMenu({ channel, name, can, actions }: Pick<ChannelRowProps, "channel" | "can"> & { name: string; actions: ChannelActions }) {
  const t = useTranslations("voice.menu");
  const tVoice = useTranslations("voice");
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon" className={cn("size-8 shrink-0", channel.picture && "text-white hover:bg-black/40 hover:text-white")} aria-label={t("channel", { name: name || tVoice("line") })}>
          <MoreHorizontal />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-52">
        <DropdownMenuItem onSelect={() => actions.onOpen({ kind: "edit", channel })}>{t("edit")}</DropdownMenuItem>
        <DropdownMenuItem onSelect={() => actions.onOpen({ kind: "look", channel })}>{t("look")}</DropdownMenuItem>
        {channel.divider == null && <DropdownMenuItem onSelect={() => actions.onOpen({ kind: "create", parent: channel.id, divider: false })}>{t("inside")}</DropdownMenuItem>}
        <DropdownMenuSeparator />
        <DropdownMenuItem disabled={!can.up} onSelect={() => actions.onStep(channel, "up")}>
          {t("up")}
        </DropdownMenuItem>
        <DropdownMenuItem disabled={!can.down} onSelect={() => actions.onStep(channel, "down")}>
          {t("down")}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem variant="destructive" disabled={channel.entry} onSelect={() => actions.onOpen({ kind: "delete", channel })}>
          {t("delete")}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
