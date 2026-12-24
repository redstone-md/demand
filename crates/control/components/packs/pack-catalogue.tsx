import type { PackCard, PackShelf, PackVersion } from "@volt/api";
import { KeyRound, PackageSearch, TriangleAlert } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { PackTile } from "@/components/packs/pack-card";
import { PackDialog } from "@/components/packs/pack-dialog";
import { PackFiltersBar } from "@/components/packs/pack-filters";
import { packKey, usePackSearch, type PackFilters } from "@/components/packs/use-pack-search";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Skeleton } from "@/components/ui/skeleton";
import { useServerText } from "@/lib/i18n/server-text";
import { gsap, motionAllowed } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

const START: PackFilters = { query: "", source: null, category: null, loader: null, gameVersion: null, sort: "popular" };
const GRID = "grid gap-3.5 @xl:grid-cols-2 @4xl:grid-cols-3 @6xl:grid-cols-4";

interface PackCatalogueProps {
  shelf: PackShelf;
  /** Takes a pack and its chosen version, if any; without it the pack leads to a new server. */
  onPick?: (pack: PackCard, version?: PackVersion) => void;
}

/** The packs of every source: filters that stay, and cards that scroll below them. */
export function PackCatalogue({ shelf, onPick }: PackCatalogueProps) {
  const t = useTranslations("packs");
  const text = useServerText();
  const [filters, setFilters] = useState(START);
  const [opened, setOpened] = useState<PackCard | null>(null);
  const keyless = filters.source === "curseforge" && !shelf.curseforgeReady;
  // Technic and the reader's own packs are found by name only; the filters come back with another source.
  const own = filters.source === "file";
  const asked = own || filters.source === "technic" ? { ...START, source: filters.source, query: filters.query } : filters;
  const search = usePackSearch(asked, !keyless);
  const { packs, loading, error, more } = search;
  const bare = own && !filters.query.trim();
  const list = useRef<HTMLUListElement>(null);
  const sentinel = useRef<HTMLDivElement>(null);
  const shown = useRef(0);

  useEffect(() => {
    const target = sentinel.current;
    if (!target || error) return;
    const observer = new IntersectionObserver((entries) => entries.some((entry) => entry.isIntersecting) && more(), { rootMargin: "600px" });
    observer.observe(target);
    return () => observer.disconnect();
  }, [more, error]);

  // Cards that were not there before rise in; a page added below leaves the others still.
  useLayoutEffect(() => {
    const cards = [...(list.current?.children ?? [])];
    const from = cards.length > shown.current ? shown.current : 0;
    shown.current = cards.length;
    const fresh = cards.slice(from, from + 12);
    if (!fresh.length || !motionAllowed()) return;
    const tween = gsap.fromTo(fresh, { autoAlpha: 0, y: 12 }, { autoAlpha: 1, y: 0, stagger: 0.03, clearProps: "opacity,visibility,transform" });
    return () => void tween.progress(1).kill();
  }, [packs]);

  return (
    <>
      <div className="border-b px-4 py-4 @4xl:px-6">
        <PackFiltersBar shelf={shelf} filters={filters} onChange={(change) => setFilters((current) => ({ ...current, ...change }))} />
      </div>
      <div className="min-h-0 flex-1 px-4 py-4 tall:overflow-y-auto @4xl:px-6">
        {keyless ? (
          <CurseForgeKey canAdd={shelf.canAddKey} />
        ) : (
          <>
            {search.problems.map((problem) => (
              <p key={problem} role="status" className="mb-3.5 flex items-center gap-2 rounded-xl border bg-muted/30 px-4 py-2.5 text-sm text-muted-foreground">
                <TriangleAlert className="size-4 shrink-0 text-chart-4" aria-hidden="true" /> {text(problem)}
              </p>
            ))}
            {packs.length === 0 && loading && <LoadingCards />}
            {packs.length === 0 && !loading && (
              <Empty className="min-h-80">
                <EmptyHeader>
                  <EmptyMedia variant="icon">
                    <PackageSearch />
                  </EmptyMedia>
                  <EmptyTitle>{error ? t("failed") : t(bare ? "own.emptyTitle" : "emptyTitle")}</EmptyTitle>
                  <EmptyDescription>{error ?? t(bare ? "own.emptyText" : "emptyText")}</EmptyDescription>
                </EmptyHeader>
                {error && (
                  <EmptyContent>
                    <Button variant="outline" onClick={search.retry}>
                      {t("retry")}
                    </Button>
                  </EmptyContent>
                )}
              </Empty>
            )}
            <ul ref={list} aria-label={t("title")} aria-busy={loading} className={cn(GRID, "transition-opacity", loading && packs.length > 0 && "opacity-60")}>
              {packs.map((pack) => (
                <li key={packKey(pack)} className="min-w-0">
                  <PackTile pack={pack} onOpen={setOpened} />
                </li>
              ))}
            </ul>
            <div ref={sentinel} className="flex min-h-12 items-center justify-center pt-3 text-sm text-muted-foreground">
              {packs.length > 0 && loading && (
                <span role="status" className="flex items-center gap-2">
                  <CubeSpinner /> {t("loading")}
                </span>
              )}
              {packs.length > 0 && error && (
                <Button variant="outline" size="sm" onClick={search.retry}>
                  {t("loadMore")}
                </Button>
              )}
              {packs.length > 0 && search.done && t("end")}
            </div>
          </>
        )}
      </div>
      <PackDialog
        pack={opened}
        onClose={() => setOpened(null)}
        onDeleted={() => {
          setOpened(null);
          search.reload();
        }}
        onPick={
          onPick &&
          ((pack, version) => {
            setOpened(null);
            onPick(pack, version);
          })
        }
      />
    </>
  );
}

function LoadingCards() {
  const t = useTranslations("packs");
  return (
    <div role="status" className={GRID}>
      <span className="sr-only">{t("loading")}</span>
      {Array.from({ length: 8 }, (_, index) => (
        <div key={index} className="grid gap-3 overflow-hidden rounded-2xl border">
          <Skeleton className="h-28 rounded-none" />
          <div className="grid gap-2.5 px-4 pb-5">
            <Skeleton className="h-4 w-2/3" />
            <Skeleton className="h-3 w-1/3" />
            <Skeleton className="h-8" />
          </div>
        </div>
      ))}
    </div>
  );
}

/** Instead of CurseForge's packs while the instance has no key: how to get one, or whom to ask. */
function CurseForgeKey({ canAdd }: { canAdd: boolean }) {
  const t = useTranslations("packs.key");
  return (
    <Empty className="min-h-80">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <KeyRound />
        </EmptyMedia>
        <EmptyTitle>{t("title")}</EmptyTitle>
        <EmptyDescription>{canAdd ? t("admin") : t("member")}</EmptyDescription>
      </EmptyHeader>
      {canAdd && (
        <EmptyContent className="flex-row justify-center">
          <Button asChild variant="outline">
            <a href="https://console.curseforge.com" target="_blank" rel="noreferrer">
              {t("get")}
            </a>
          </Button>
          <Button asChild>
            <Link href="/admin">{t("enter")}</Link>
          </Button>
        </EmptyContent>
      )}
    </Empty>
  );
}
