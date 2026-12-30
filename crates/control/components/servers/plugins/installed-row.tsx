import type { InstalledItem } from "@volt/api";
import { ArrowUpCircle, MoreHorizontal, Power, PowerOff, RotateCw, SlidersHorizontal, Trash2 } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { itemTitle, shortDate } from "@/components/servers/plugins/format";
import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import { ToneBadge } from "@/components/servers/plugins/tone-badge";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { TableCell, TableRow } from "@/components/ui/table";
import { cn } from "@/lib/utils";

export interface RowActions {
  onUpdate: (item: InstalledItem) => void;
  onToggle: (item: InstalledItem) => void;
  onRemove: (item: InstalledItem) => void;
  /** Opens the settings and permissions; only Rust plugins have them here. */
  onOpen?: (item: InstalledItem) => void;
  /** Loads the plugin anew in the running game. */
  onReload?: (item: InstalledItem) => void;
  /** Whether the row's project is being installed. */
  busy: (item: InstalledItem) => boolean;
}

/** One installed file: what it is, its version and state, and its actions. */
export function InstalledRow({ item, actions }: { item: InstalledItem; actions: RowActions }) {
  const t = useTranslations("plugins.installed");
  const locale = useLocale();
  const title = itemTitle(item);
  const busy = actions.busy(item);
  const { onOpen, onReload } = actions;
  return (
    <TableRow className={cn(!item.enabled && "opacity-60")}>
      {/* The name takes what the other columns leave, so they carry no widths of their own. */}
      <TableCell className="w-full max-w-0 pl-4">
        <div className="flex min-w-0 items-center gap-3">
          <ProjectIcon title={title} iconUrl={item.project?.iconUrl} color={item.project?.color} className="size-9" />
          <div className="min-w-0">
            {onOpen ? (
              <button
                type="button"
                aria-label={t("open", { name: title })}
                onClick={() => onOpen(item)}
                className="block max-w-full truncate rounded-sm font-medium hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
              >
                {title}
              </button>
            ) : (
              <p className="truncate font-medium">{title}</p>
            )}
            {item.problem ? (
              <p className="line-clamp-2 text-xs whitespace-normal text-danger" title={item.problem}>{item.problem}</p>
            ) : (
              <p className="truncate text-xs text-muted-foreground">{item.project?.description || item.fileName}</p>
            )}
            {/* A narrow list has no column for the state and names only what differs from an up-to-date mod. */}
            {(item.problem || item.update || !item.project || !item.enabled) && (
              <div className="mt-1 flex min-w-0 @xl:hidden">
                <Status item={item} />
              </div>
            )}
          </div>
        </div>
      </TableCell>
      <TableCell className="hidden max-w-40 truncate font-mono text-xs @3xl:table-cell" title={item.version?.number}>
        {item.version?.number ?? "—"}
      </TableCell>
      <TableCell className="hidden @xl:table-cell">
        <Status item={item} />
      </TableCell>
      <TableCell className="hidden max-w-48 truncate font-mono text-xs text-muted-foreground @6xl:table-cell" title={item.fileName}>
        {item.fileName}
        <span className="block font-sans">{formatBytes(item.size)}</span>
      </TableCell>
      <TableCell className="hidden text-muted-foreground tabular-nums @4xl:table-cell">
        {item.modified ? shortDate(item.modified, locale) : "—"}
      </TableCell>
      <TableCell className="pr-4 text-right">
        <div className="flex items-center justify-end gap-1">
          {item.update && (
            <Button size="sm" variant="outline" disabled={busy} onClick={() => actions.onUpdate(item)} className="hidden @3xl:inline-flex">
              <ArrowUpCircle /> {t("update")}
            </Button>
          )}
          {onOpen && (
            <Button size="icon" variant="ghost" className="hidden size-8 @xl:inline-flex" aria-label={t("open", { name: title })} onClick={() => onOpen(item)}>
              <SlidersHorizontal />
            </Button>
          )}
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="ghost" size="icon" className="size-8" aria-label={t("actions", { name: title })}>
                <MoreHorizontal />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              {onOpen && (
                <DropdownMenuItem onSelect={() => onOpen(item)}>
                  <SlidersHorizontal /> {t("settings")}
                </DropdownMenuItem>
              )}
              {onReload && item.enabled && (
                <DropdownMenuItem onSelect={() => onReload(item)}>
                  <RotateCw /> {t("reload")}
                </DropdownMenuItem>
              )}
              {item.project && (
                <DropdownMenuItem disabled={busy} onSelect={() => actions.onUpdate(item)}>
                  <ArrowUpCircle /> {t("update")}
                </DropdownMenuItem>
              )}
              <DropdownMenuItem onSelect={() => actions.onToggle(item)}>
                {item.enabled ? <PowerOff /> : <Power />} {item.enabled ? t("disable") : t("enable")}
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem variant="destructive" onSelect={() => actions.onRemove(item)}>
                <Trash2 /> {t("remove")}
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </TableCell>
    </TableRow>
  );
}

function Status({ item }: { item: InstalledItem }) {
  const t = useTranslations("plugins.installed");
  if (!item.enabled) return <ToneBadge tone="muted">{t("statusDisabled")}</ToneBadge>;
  if (item.problem) return <ToneBadge tone="bad">{t("statusProblem")}</ToneBadge>;
  if (item.update) {
    return (
      <ToneBadge tone="warn">
        <span className="truncate">{t("statusUpdate", { version: item.update.number })}</span>
      </ToneBadge>
    );
  }
  if (!item.project) return <ToneBadge tone="muted">{t("statusManual")}</ToneBadge>;
  return <ToneBadge tone="good">{t("statusCurrent")}</ToneBadge>;
}
