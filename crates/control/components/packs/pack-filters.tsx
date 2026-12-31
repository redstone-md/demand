import type { PackShelf } from "@volt/api";
import { Search } from "lucide-react";
import { useTranslations } from "use-intl";

import { OptionSelect } from "@/components/app/option-select";
import { LOADERS, SOURCE_NAMES, SOURCES, SourceIcon } from "@/components/packs/source";
import type { PackFilters } from "@/components/packs/use-pack-search";
import { Input } from "@/components/ui/input";
import { cn } from "@/lib/utils";

const SORTS = ["popular", "downloads", "updated", "newest"] as const;

interface PackFiltersBarProps {
  shelf: Pick<PackShelf, "categories" | "gameVersions">;
  filters: PackFilters;
  onChange: (change: Partial<PackFilters>) => void;
}

/** Search, source, loader, game version and order of the catalogue, with its categories below. */
export function PackFiltersBar({ shelf, filters, onChange }: PackFiltersBarProps) {
  const t = useTranslations("packs");
  const { source } = filters;
  const byName = source === "technic" || source === "file";
  const categories = shelf.categories.filter((category) => !source || category.sources.includes(source));
  const pickSource = (next: PackFilters["source"]) => {
    const kept = shelf.categories.find((category) => category.id === filters.category);
    onChange({ source: next, category: kept && next && next !== "technic" && next !== "file" && !kept.sources.includes(next) ? null : filters.category });
  };
  const chip = (id: string | null, label: string) => (
    <button
      key={id ?? "all"}
      type="button"
      aria-pressed={filters.category === id}
      onClick={() => onChange({ category: id })}
      className={cn(
        "shrink-0 rounded-full border px-3.5 py-1.5 text-sm @4xl:px-3 @4xl:py-1 font-medium transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50",
        filters.category === id ? "border-primary bg-primary text-primary-foreground" : "bg-card text-muted-foreground hover:text-foreground",
      )}
    >
      {label}
    </button>
  );
  return (
    <div className="grid min-w-0 gap-3">
      <div className={cn("grid min-w-0 items-center gap-3 @4xl:grid-cols-[minmax(0,1fr)_auto]", !byName && "@7xl:grid-cols-[minmax(0,1fr)_auto_28rem]")}>
        <div className="relative min-w-0">
          <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <Input
            type="search"
            value={filters.query}
            onChange={(event) => onChange({ query: event.target.value })}
            placeholder={t("search")}
            aria-label={t("search")}
            className="h-10 pl-9"
          />
        </div>
        <div role="group" aria-label={t("sources.label")} className="grid grid-cols-[repeat(3,auto)] rounded-lg bg-muted p-1 @xl:flex @xl:*:flex-auto">
          {([null, ...SOURCES, "file"] as const).map((name) => (
            <button
              key={name ?? "all"}
              type="button"
              aria-pressed={source === name}
              onClick={() => pickSource(name)}
              className={cn(
                "flex h-8 min-w-0 items-center justify-center gap-1.5 rounded-md px-1.5 text-sm @md:px-3 font-medium transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50",
                source === name ? "bg-background text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground",
              )}
            >
              {name && <SourceIcon source={name} className="size-3.5 shrink-0 @max-xs:hidden" />}
              <span className="truncate">{name === "file" ? t("sources.own") : name ? SOURCE_NAMES[name] : t("sources.all")}</span>
            </button>
          ))}
        </div>
        {!byName && (
          <div className="grid grid-cols-2 gap-2 @lg:grid-cols-3 @4xl:col-span-2 @7xl:col-span-1">
            <OptionSelect
              value={filters.loader ?? ""}
              onValueChange={(next) => onChange({ loader: LOADERS.find((loader) => loader === next) ?? null })}
              aria-label={t("loaders.label")}
              options={[{ value: "", label: t("loaders.all") }, ...LOADERS.map((loader) => ({ value: loader, label: t(`loaders.${loader}`) }))]}
            />
            {shelf.gameVersions.length > 0 && (
              <OptionSelect
                value={filters.gameVersion ?? ""}
                onValueChange={(next) => onChange({ gameVersion: next || null })}
                aria-label={t("version.label")}
                options={[{ value: "", label: t("version.all") }, ...shelf.gameVersions.map((version) => ({ value: version, label: version }))]}
              />
            )}
            <div className="col-span-2 @lg:col-span-1">
              <OptionSelect value={filters.sort} onValueChange={(sort) => onChange({ sort })} aria-label={t("sorts.label")} options={SORTS.map((sort) => ({ value: sort, label: t(`sorts.${sort}`) }))} />
            </div>
          </div>
        )}
      </div>
      {byName ? (
        <p className="py-1 text-sm text-muted-foreground">{source === "file" ? t("own.text") : t("technic")}</p>
      ) : (
        <div role="group" aria-label={t("categories.label")} className="-mx-4 flex min-w-0 gap-2 overflow-x-auto px-4 py-0.5 [scrollbar-width:none] @4xl:mx-0 @4xl:flex-wrap @4xl:px-0">
          {chip(null, t("categories.all"))}
          {categories.map(({ id }) => chip(id, t(`categories.${id}` as "categories.all")))}
        </div>
      )}
    </div>
  );
}
