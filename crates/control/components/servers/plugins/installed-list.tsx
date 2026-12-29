import type { InstalledItem, InstalledView, PlatformView } from "@volt/api";
import { ArrowUpCircle, PackageOpen, Search, TriangleAlert } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslations } from "use-intl";

import { itemTitle } from "@/components/servers/plugins/format";
import { InstalledRow, type RowActions } from "@/components/servers/plugins/installed-row";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { Table, TableBody, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { cn } from "@/lib/utils";
import { useServerText } from "@/lib/i18n/server-text";

type Filter = "all" | "problems" | "updates" | "manual" | "disabled";

const FILTERS: Record<Filter, (item: InstalledItem) => boolean> = {
  all: () => true,
  problems: (item) => Boolean(item.problem),
  updates: (item) => Boolean(item.update),
  manual: (item) => !item.project,
  disabled: (item) => !item.enabled,
};

interface InstalledListProps extends RowActions {
  platform: PlatformView;
  view?: InstalledView;
  loading: boolean;
  error?: string;
  onUpdateAll: (items: InstalledItem[]) => void;
  onOpenCatalog: () => void;
}

/** The files of the content folder with update banner, search, filters and row actions. */
export function InstalledList({ platform, view, loading, error, onUpdateAll, onOpenCatalog, ...actions }: InstalledListProps) {
  const t = useTranslations("plugins.installed");
  const { kind, extension, live } = platform;
  const serverText = useServerText();
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const items = view?.items ?? [];
  const updates = items.filter(FILTERS.updates);
  const shown = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return items.filter(
      (item) =>
        FILTERS[filter](item) &&
        (!needle || item.fileName.toLowerCase().includes(needle) || itemTitle(item).toLowerCase().includes(needle)),
    );
  }, [items, filter, query]);

  if (!view && loading) {
    return (
      <div className="flex flex-col gap-3 p-4" aria-busy="true">
        {[0, 1, 2, 3].map((row) => (
          <div key={row} className="flex items-center gap-3">
            <Skeleton className="size-9 rounded-lg" />
            <div className="flex flex-1 flex-col gap-1.5">
              <Skeleton className="h-4 w-1/3" />
              <Skeleton className="h-3 w-1/2" />
            </div>
          </div>
        ))}
      </div>
    );
  }
  if (!view) {
    return (
      <Empty className="py-12">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <TriangleAlert />
          </EmptyMedia>
          <EmptyTitle>{t("loadError")}</EmptyTitle>
          <EmptyDescription>{error && serverText(error)}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    );
  }
  if (items.length === 0) {
    return (
      <Empty className="py-12">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <PackageOpen />
          </EmptyMedia>
          <EmptyTitle>{t("emptyTitle", { kind })}</EmptyTitle>
          <EmptyDescription>{t("emptyText", { kind, extension })}</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <Button onClick={onOpenCatalog}>{t("openCatalog")}</Button>
        </EmptyContent>
      </Empty>
    );
  }

  const count = (name: Filter) => items.filter(FILTERS[name]).length;
  return (
    <div className="flex flex-col">
      {updates.length > 0 && (
        <div className="flex flex-wrap items-center justify-between gap-3 border-b bg-chart-4/5 px-4 py-3 text-sm">
          <p className="flex min-w-0 items-center gap-2">
            <ArrowUpCircle className="size-4 shrink-0 text-chart-4" aria-hidden="true" />
            <span className="truncate">
              {t("banner", {
                count: updates.length,
                names: updates.slice(0, 3).map((item) => itemTitle(item)).join(", "),
              })}
            </span>
          </p>
          <Button size="sm" variant="outline" onClick={() => onUpdateAll(updates)}>
            {t("updateAll")}
          </Button>
        </div>
      )}
      {view.catalogError && (
        <p role="status" className="flex items-center gap-2 border-b px-4 py-2 text-xs text-muted-foreground">
          <TriangleAlert className="size-3.5 shrink-0 text-chart-4" aria-hidden="true" />
          {t("catalogError", { message: view.catalogError })}
        </p>
      )}
      <div className="flex flex-wrap items-center gap-3 border-b px-4 py-3">
        <div className="relative min-w-48 flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <Input
            type="search"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={t("search")}
            aria-label={t("search")}
            className="pl-8"
          />
        </div>
        <div role="group" aria-label={t("filters")} className="flex flex-wrap gap-1">
          {(Object.keys(FILTERS) as Filter[]).filter((name) => name !== "problems" || filter === name || count(name) > 0).map((name) => (
            <button
              key={name}
              type="button"
              aria-pressed={filter === name}
              onClick={() => setFilter(name)}
              className={cn(
                "inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-xs font-medium transition-colors focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none",
                filter === name ? "border-primary/40 bg-primary/10 text-foreground" : "text-muted-foreground hover:text-foreground",
              )}
            >
              {t(name)}
              <span className="rounded-full bg-muted px-1.5 tabular-nums">{count(name)}</span>
            </button>
          ))}
        </div>
      </div>
      {shown.length === 0 ? (
        <p className="px-4 py-10 text-center text-sm text-muted-foreground">{t("noMatch")}</p>
      ) : (
        <Table aria-label={t("label")} aria-busy={loading}>
          <TableHeader>
            <TableRow>
              <TableHead className="pl-4">{t("name")}</TableHead>
              <TableHead className="hidden @3xl:table-cell">{t("version")}</TableHead>
              <TableHead className="hidden @xl:table-cell">{t("status")}</TableHead>
              <TableHead className="hidden @6xl:table-cell">{t("file")}</TableHead>
              <TableHead className="hidden @4xl:table-cell">{t("date")}</TableHead>
              <TableHead className="w-12 pr-4">
                <span className="sr-only">{t("actions", { name: "" })}</span>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {shown.map((item) => (
              <InstalledRow key={item.fileName} item={item} actions={actions} />
            ))}
          </TableBody>
        </Table>
      )}
      <p className="border-t px-4 py-3 text-xs text-muted-foreground">
        {t("count", { count: items.length, folder: view.folder })} · {t("hint", { live: String(live) })}
      </p>
    </div>
  );
}
