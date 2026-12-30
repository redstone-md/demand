import type { CatalogHit, PlatformView } from "@volt/api";
import { LayoutGrid, Rows3, Search, SearchX } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { CatalogCard, CatalogRow, categoryLabel, type HitHandlers, type HitState } from "@/components/servers/plugins/catalog-card";
import { SelectionBar } from "@/components/servers/plugins/selection-bar";
import { useCatalogSearch } from "@/components/servers/plugins/use-catalog-search";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect } from "@/components/ui/native-select";
import { Switch } from "@/components/ui/switch";
import { Table, TableBody, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { cn } from "@/lib/utils";

const LAYOUT_KEY = "demand.plugins.layout";
type Layout = "cards" | "table";

interface CatalogPanelProps {
  serverId: string;
  platform: PlatformView;
  isInstalled: (projectId: string) => boolean;
  isInstalling: (projectId: string, slug: string) => boolean;
  onInstall: (hit: CatalogHit) => void;
  onDetails: (hit: CatalogHit) => void;
  onInstallMany: (hits: CatalogHit[]) => void;
}

/** The catalog of Modrinth or uMod for this server: search, sort, categories, compatibility and infinite scroll. */
export function CatalogPanel({ serverId, platform, isInstalled, isInstalling, onInstall, onDetails, onInstallMany }: CatalogPanelProps) {
  const t = useTranslations("plugins.catalog");
  const incompatibleId = useId();
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState<string | null>(null);
  const [sort, setSort] = useState(platform.sorts[0] ?? "");
  const [incompatible, setIncompatible] = useState(false);
  const [layout, setLayout] = useState<Layout>("cards");
  const [selected, setSelected] = useState<Map<string, CatalogHit>>(new Map());
  const search = useCatalogSearch(serverId, { query, category, sort, incompatible });
  const sentinel = useRef<HTMLDivElement>(null);
  const { more } = search;

  useEffect(() => {
    const saved = window.localStorage.getItem(LAYOUT_KEY);
    if (saved === "cards" || saved === "table") setLayout(saved);
  }, []);
  const chooseLayout = (next: Layout) => {
    setLayout(next);
    window.localStorage.setItem(LAYOUT_KEY, next);
  };

  useEffect(() => {
    const target = sentinel.current;
    if (!target || search.error) return;
    const observer = new IntersectionObserver((entries) => entries.some((entry) => entry.isIntersecting) && more(), {
      rootMargin: "400px",
    });
    observer.observe(target);
    return () => observer.disconnect();
  }, [more, search.error, search.hits.length]);

  const handlers: HitHandlers = {
    onInstall,
    onDetails,
    onSelect: (hit, on) =>
      setSelected((current) => {
        const next = new Map(current);
        if (on) next.set(hit.projectId, hit);
        else next.delete(hit.projectId);
        return next;
      }),
  };
  const stateOf = (hit: CatalogHit): HitState => ({
    installed: isInstalled(hit.projectId),
    installing: isInstalling(hit.projectId, hit.slug),
    selected: selected.has(hit.projectId),
    gameVersion: platform.gameVersion,
    anyVersion: platform.live,
  });
  const filtered = Boolean(platform.gameVersion) && !incompatible;

  return (
    <section aria-label={t("label", { catalog: platform.catalog })} className="flex flex-col gap-4 p-4">
      <div className="flex flex-wrap items-center gap-3">
        <div className="relative min-w-56 flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <Input type="search" value={query} onChange={(event) => setQuery(event.target.value)} placeholder={t("search", { catalog: platform.catalog })} aria-label={t("search", { catalog: platform.catalog })} className="pl-8" />
        </div>
        <div className="w-48">
          <NativeSelect value={sort} onChange={(event) => setSort(event.target.value)} aria-label={t("sort")}>
            {platform.sorts.map((name) => (
              <option key={name} value={name}>
                {t(`sorts.${name}` as "sorts.relevance")}
              </option>
            ))}
          </NativeSelect>
        </div>
        {platform.gameVersion && (
          <Label htmlFor={incompatibleId} className="flex items-center gap-2 text-sm font-normal">
            <Switch id={incompatibleId} checked={incompatible} onCheckedChange={setIncompatible} />
            {t("incompatible")}
          </Label>
        )}
        <div role="group" aria-label={t("layout")} className="flex rounded-md border p-0.5">
          {(["cards", "table"] as const).map((name) => (
            <Button
              key={name}
              size="icon"
              variant={layout === name ? "secondary" : "ghost"}
              className="size-7"
              aria-pressed={layout === name}
              aria-label={t(name)}
              onClick={() => chooseLayout(name)}
            >
              {name === "cards" ? <LayoutGrid /> : <Rows3 />}
            </Button>
          ))}
        </div>
      </div>
      <div className="flex flex-col gap-2">
        {platform.categories.length > 0 && <div role="group" aria-label={t("categoriesLabel")} className="-mx-1 flex gap-1 overflow-x-auto px-1 pb-1">
          {[null, ...platform.categories].map((name) => (
            <button
              key={name ?? "all"}
              type="button"
              aria-pressed={category === name}
              onClick={() => setCategory(name)}
              className={cn(
                "shrink-0 rounded-full border px-3 py-1 text-xs font-medium transition-colors focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none",
                category === name ? "border-primary/40 bg-primary/10 text-foreground" : "text-muted-foreground hover:text-foreground",
              )}
            >
              {name ? categoryLabel(t, name) : t("categories.all")}
            </button>
          ))}
        </div>}
        <p role="status" className="shrink-0 text-xs text-muted-foreground">
          {t("status", { total: search.total, shown: search.hits.length })}
          {filtered && ` · ${t("compatibleWith", { software: platform.software, version: platform.gameVersion ?? "" })}`}
        </p>
      </div>
      {search.hits.length === 0 && !search.loading ? (
        <Empty className="py-12">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <SearchX />
            </EmptyMedia>
            <EmptyTitle>{search.error ? t("error") : t("emptyTitle")}</EmptyTitle>
            <EmptyDescription>
              {search.error ?? (query.trim() ? t("emptyQuery", { query: query.trim() }) : t("emptyFilters"))}
            </EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : layout === "cards" ? (
        <div className="grid gap-3 @xl:grid-cols-2 @4xl:grid-cols-3">
          {search.hits.map((hit) => (
            <CatalogCard key={hit.projectId} hit={hit} state={stateOf(hit)} {...handlers} />
          ))}
        </div>
      ) : (
        <div className="overflow-hidden rounded-xl border">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead className="w-10 pl-4" />
                <TableHead>{t("project")}</TableHead>
                <TableHead className="hidden w-28 @xl:table-cell">{t("downloads")}</TableHead>
                {!platform.live && <TableHead className="hidden w-40 @4xl:table-cell">{t("versions")}</TableHead>}
                <TableHead className="hidden w-32 @3xl:table-cell">{t("updated")}</TableHead>
                <TableHead className="pr-4" />
              </TableRow>
            </TableHeader>
            <TableBody>
              {search.hits.map((hit) => (
                <CatalogRow key={hit.projectId} hit={hit} state={stateOf(hit)} {...handlers} />
              ))}
            </TableBody>
          </Table>
        </div>
      )}
      <div ref={sentinel} className="flex min-h-10 items-center justify-center text-sm text-muted-foreground">
        {search.loading ? (
          <span role="status" className="flex items-center gap-2"><CubeSpinner /> {t("loading")}</span>
        ) : search.error && search.hits.length > 0 ? (
          <Button variant="outline" size="sm" onClick={search.retry}>
            {t("loadMore")}
          </Button>
        ) : (
          search.done && search.hits.length > 0 && <span>{t("end")}</span>
        )}
      </div>
      <SelectionBar
        selected={[...selected.values()]}
        onClear={() => setSelected(new Map())}
        onInstall={(hits) => {
          onInstallMany(hits);
          setSelected(new Map());
        }}
      />
    </section>
  );
}
