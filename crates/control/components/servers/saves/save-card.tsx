import type { SaveView, ServerView } from "@volt/api";
import { Copy, Ellipsis, Map, PencilLine, Play, Trash2 } from "lucide-react";
import { useFormatter, useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { ToneBadge } from "@/components/servers/plugins/tone-badge";
import { SaveMark } from "@/components/servers/saves/save-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";

export type SaveAction = "rename" | "duplicate" | "delete" | "switch";

interface SaveCardProps {
  save: SaveView;
  server: ServerView;
  busy: boolean;
  onAction: (action: SaveAction, save: SaveView) => void;
}

/** A stored save: what it is, and the button that puts it in play. */
export function SaveCard({ save, server, busy, onAction }: SaveCardProps) {
  const t = useTranslations("saves");
  const format = useFormatter();
  const name = save.name || t("facts.unnamed");
  const fresh = save.bytes === 0;
  const age = save.playedAt > 0 ? format.relativeTime(new Date(save.playedAt * 1000), new Date()) : "";
  return (
    <article className="flex min-w-0 flex-col gap-3 rounded-xl border bg-background/40 p-3.5 transition-colors hover:border-primary/40">
      <div className="flex min-w-0 items-start gap-3">
        <SaveMark save={save} server={server} />
        <div className="min-w-0 flex-1">
          <h3 className="truncate font-medium" title={name}>{name}</h3>
          <p className="truncate text-xs text-muted-foreground tabular-nums">
            {fresh ? t("facts.freshShort") : `${formatBytes(save.bytes)} · ${age}`}
          </p>
        </div>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button size="icon" variant="ghost" className="-mt-1 -mr-1 size-8 shrink-0" disabled={busy} aria-label={t("actions.menu", { name })}>
              <Ellipsis />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem onSelect={() => onAction("rename", save)}>
              <PencilLine /> {t("actions.rename")}
            </DropdownMenuItem>
            <DropdownMenuItem onSelect={() => onAction("duplicate", save)}>
              <Copy /> {t("actions.duplicate")}
            </DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem variant="destructive" onSelect={() => onAction("delete", save)}>
              <Trash2 /> {t("actions.delete")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      <div className="mt-auto flex min-w-0 items-center justify-between gap-2">
        <div className="flex min-w-0 flex-wrap gap-1.5">
          {save.version && (
            <Badge variant="outline" className="font-mono font-normal">
              {save.version}
            </Badge>
          )}
          {save.origin && (
            <ToneBadge tone="muted">
              <Map aria-hidden="true" /> <span className="sr-only">{t("facts.map")}</span>
              <span aria-hidden="true">CurseForge</span>
            </ToneBadge>
          )}
          {fresh && save.seed && <span className="max-w-32 truncate font-mono text-xs text-muted-foreground">{save.seed}</span>}
        </div>
        <Button size="sm" variant="secondary" className="shrink-0" disabled={busy} onClick={() => onAction("switch", save)}>
          <Play /> {t("actions.play")}
        </Button>
      </div>
    </article>
  );
}
