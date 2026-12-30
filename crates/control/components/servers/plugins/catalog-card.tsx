import type { CatalogHit } from "@volt/api";
import { CheckCircle2, Download, Info, TriangleAlert } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { compactNumber, shortDate, versionBadges } from "@/components/servers/plugins/format";
import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import { ToneBadge } from "@/components/servers/plugins/tone-badge";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { TableCell, TableRow } from "@/components/ui/table";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

export interface HitState {
  installed: boolean;
  installing: boolean;
  selected: boolean;
  /** The server's game version, when known. */
  gameVersion?: string | null;
  /** The catalog names no game versions. */
  anyVersion: boolean;
}

export interface HitHandlers {
  onInstall: (hit: CatalogHit) => void;
  onDetails: (hit: CatalogHit) => void;
  onSelect: (hit: CatalogHit, selected: boolean) => void;
}

type HitProps = { hit: CatalogHit; state: HitState } & HitHandlers;

/** Whether the hit can be picked for a bulk install. */
export function selectable(hit: CatalogHit, state: HitState): boolean {
  return !state.installed && !hit.clientOnly && hit.compatible;
}

/** A catalog result as a card: icon, title, author, description, downloads, category and versions. */
export function CatalogCard({ hit, state, ...handlers }: HitProps) {
  const t = useTranslations("plugins.catalog");
  const locale = useLocale();
  const { badges, more } = versionBadges(hit.gameVersions);
  return (
    <article className="flex min-w-0 flex-col gap-3 rounded-xl border bg-card p-4 transition-colors hover:border-primary/40">
      <header className="flex items-start gap-3">
        <ProjectIcon title={hit.title} iconUrl={hit.iconUrl} color={hit.color} />
        <div className="min-w-0 flex-1">
          <h3 className="truncate font-medium">{hit.title}</h3>
          <p className="truncate text-xs text-muted-foreground">{t("by", { author: hit.author })}</p>
        </div>
        {selectable(hit, state) && (
          <Checkbox
            checked={state.selected}
            onCheckedChange={(checked) => handlers.onSelect(hit, checked === true)}
            aria-label={t("select", { name: hit.title })}
          />
        )}
      </header>
      <p className="line-clamp-2 min-h-10 text-sm text-muted-foreground">{hit.description}</p>
      <div className="flex flex-wrap items-center gap-1.5">
        {hit.categories[0] && <Badge variant="secondary">{categoryLabel(t, hit.categories[0])}</Badge>}
        {badges.map((version) => (
          <Badge key={version} variant="outline" className="font-mono font-normal">
            {version}
          </Badge>
        ))}
        {more > 0 && <span className="text-xs text-muted-foreground">+{more}</span>}
      </div>
      <footer className="mt-auto flex flex-wrap items-center justify-between gap-2 border-t pt-3">
        <span className="flex items-center gap-1 text-xs text-muted-foreground tabular-nums">
          <Download className="size-3.5" aria-hidden="true" />
          <span className="sr-only">{t("downloads")}</span>
          {compactNumber(hit.downloads, locale)}
        </span>
        <HitAction hit={hit} state={state} {...handlers} />
      </footer>
    </article>
  );
}

/** A catalog result as a table row. */
export function CatalogRow({ hit, state, ...handlers }: HitProps) {
  const t = useTranslations("plugins.catalog");
  const locale = useLocale();
  const { badges, more } = versionBadges(hit.gameVersions, 2);
  return (
    <TableRow>
      <TableCell className="w-10 pl-4">
        {selectable(hit, state) && (
          <Checkbox
            checked={state.selected}
            onCheckedChange={(checked) => handlers.onSelect(hit, checked === true)}
            aria-label={t("select", { name: hit.title })}
          />
        )}
      </TableCell>
      <TableCell className="max-w-0">
        <div className="flex min-w-0 items-center gap-3">
          <ProjectIcon title={hit.title} iconUrl={hit.iconUrl} color={hit.color} className="size-8" />
          <div className="min-w-0">
            <p className="truncate font-medium">{hit.title}</p>
            <p className="truncate text-xs text-muted-foreground">{hit.description}</p>
          </div>
        </div>
      </TableCell>
      <TableCell className="hidden text-muted-foreground tabular-nums @xl:table-cell">{compactNumber(hit.downloads, locale)}</TableCell>
      {!state.anyVersion && <TableCell className="hidden @4xl:table-cell">
        <span className="flex flex-wrap gap-1">
          {badges.map((version) => (
            <Badge key={version} variant="outline" className="font-mono font-normal">
              {version}
            </Badge>
          ))}
          {more > 0 && <span className="text-xs text-muted-foreground">+{more}</span>}
        </span>
      </TableCell>}
      <TableCell className="hidden text-muted-foreground tabular-nums @3xl:table-cell">
        {hit.updated ? shortDate(hit.updated, locale) : "—"}
      </TableCell>
      <TableCell className="pr-4 text-right">
        <HitAction hit={hit} state={state} {...handlers} />
      </TableCell>
    </TableRow>
  );
}

/** The hit's action, by priority: installed, installing, client-only, other game version, install. */
function HitAction({ hit, state, onInstall, onDetails }: HitProps) {
  const t = useTranslations("plugins.catalog");
  if (state.installed) {
    return (
      <ToneBadge tone="good">
        <CheckCircle2 /> {t("installed")}
      </ToneBadge>
    );
  }
  if (state.installing) {
    return (
      <Button size="sm" disabled>
        <CubeSpinner /> {t("installing")}
      </Button>
    );
  }
  if (hit.clientOnly) {
    return (
      <Tooltip>
        <TooltipTrigger asChild>
          <span tabIndex={0}>
            <Button size="sm" variant="outline" disabled>
              {t("clientOnly")}
            </Button>
          </span>
        </TooltipTrigger>
        <TooltipContent>{t("clientOnlyText")}</TooltipContent>
      </Tooltip>
    );
  }
  const details = (
    <Button size="sm" variant="outline" onClick={() => onDetails(hit)}>
      <Info /> {t("details")}
    </Button>
  );
  if (!hit.compatible && state.gameVersion) {
    return (
      <span className="ml-auto flex flex-wrap items-center justify-end gap-2">
        <ToneBadge tone="warn">
          <TriangleAlert /> {t("notFor", { version: state.gameVersion })}
        </ToneBadge>
        {details}
      </span>
    );
  }
  return (
    <span className="ml-auto flex flex-wrap items-center justify-end gap-2">
      {details}
      <Button size="sm" onClick={() => onInstall(hit)}>
        {t("install")}
      </Button>
    </span>
  );
}

/** A category's label; unknown ones show as they are. */
export function categoryLabel(t: ReturnType<typeof useTranslations<"plugins.catalog">>, category: string): string {
  const key = `categories.${category}` as "categories.all";
  return t.has(key) ? t(key) : category;
}
