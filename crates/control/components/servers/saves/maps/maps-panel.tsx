import { mapCatalog, type MapCatalog, type MapHit, type MapSort, type SaveJob, type SaveView, type ServerView } from "@volt/api";
import { CloudOff, MapPinOff, Search } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { CubeLoader, CubeSpinner } from "@/components/motion/cube-loader";
import { MapCard } from "@/components/servers/saves/maps/map-card";
import { MapDialog } from "@/components/servers/saves/maps/map-dialog";
import { MapsWithoutKey } from "@/components/servers/saves/maps/maps-without-key";
import { useMapSearch } from "@/components/servers/saves/maps/use-map-search";
import type { PlayState } from "@/components/servers/saves/play-now";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Input } from "@/components/ui/input";
import { NativeSelect } from "@/components/ui/native-select";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";
import { cn } from "@/lib/utils";

const SORTS: MapSort[] = ["popularity", "downloads", "updated", "newest", "name"];
/** CurseForge counts no further than this. */
const MOST = 10_000;

interface MapsPanelProps {
  server: ServerView;
  state: PlayState;
  /** The change that runs now. */
  job: SaveJob | null;
  saves: SaveView[];
  onStarted: (job: SaveJob) => void;
  onImport: () => void;
}

/** CurseForge's worlds for a Minecraft server. Nothing it answers is kept, as its terms ask. */
export function MapsPanel({ server, state, job, saves, onStarted, onImport }: MapsPanelProps) {
  const t = useTranslations("saves.maps");
  const retry = useTranslations("saves.actions")("retry");
  const actionMessage = useActionMessage();
  const [catalog, setCatalog] = useState<MapCatalog>();
  const [error, setError] = useState<string>();
  const load = useCallback(async () => {
    setError(undefined);
    try {
      setCatalog(await mapCatalog({ id: server.id }));
    } catch (failure) {
      setError(actionMessage(failure));
    }
  }, [server.id, actionMessage]);
  const connected = catalog?.connected;
  useEffect(() => {
    // Asked again on a visit until there is a key, which the reader may have added just now.
    if (!connected) void load();
  }, [connected, load]);

  if (!catalog) {
    return error ? (
      <Empty className="rounded-2xl border border-solid bg-card">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <CloudOff />
          </EmptyMedia>
          <EmptyTitle>{t("failed")}</EmptyTitle>
          <EmptyDescription>{error}</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <Button size="sm" variant="outline" onClick={() => void load()}>
            {retry}
          </Button>
        </EmptyContent>
      </Empty>
    ) : (
      <div className="grid flex-1 place-items-center rounded-2xl border bg-card py-16">
        <CubeLoader label={t("loading")} />
      </div>
    );
  }
  if (!catalog.connected) return <MapsWithoutKey admin={catalog.admin} onImport={onImport} />;
  return <Catalog server={server} catalog={catalog} state={state} job={job} saves={saves} onStarted={onStarted} onImport={onImport} />;
}

function Catalog({ server, catalog, state, job, saves, onStarted, onImport }: MapsPanelProps & { catalog: MapCatalog }) {
  const t = useTranslations("saves.maps");
  const retry = useTranslations("saves.actions")("retry");
  const own = catalog.gameVersion ?? "";
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState<number | null>(null);
  const [gameVersion, setGameVersion] = useState(own);
  const [sort, setSort] = useState<MapSort>("popularity");
  const [opened, setOpened] = useState<MapHit | null>(null);
  const search = useMapSearch(server.id, { query, category, gameVersion, sort });
  const sentinel = useRef<HTMLDivElement>(null);
  const { more } = search;
  const versions = own && !catalog.gameVersions.includes(own) ? [own, ...catalog.gameVersions] : catalog.gameVersions;
  const here = new Set(saves.flatMap((save) => (save.origin ? [save.origin.project] : [])));
  const named = (id: number, name: string) => (t.has(`names.c${id}` as "names.c248") ? t(`names.c${id}` as "names.c248") : name);

  useEffect(() => {
    const target = sentinel.current;
    if (!target) return;
    const observer = new IntersectionObserver((entries) => entries.some((entry) => entry.isIntersecting) && more());
    observer.observe(target);
    return () => observer.disconnect();
  }, [more, search.hits.length]);

  return (
    <section aria-label={t("label")} className="flex min-h-0 min-w-0 flex-1 flex-col rounded-2xl border bg-card">
      <div className="grid shrink-0 gap-3 border-b p-4">
        <div className="grid gap-2.5 @2xl:grid-cols-[minmax(0,1fr)_13rem_13rem]">
          <div className="relative">
            <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
            <Input type="search" value={query} onChange={(event) => setQuery(event.target.value)} placeholder={t("search")} aria-label={t("search")} className="pl-8" />
          </div>
          <div className="grid grid-cols-2 gap-2.5 @2xl:contents">
            <NativeSelect value={gameVersion} onChange={(event) => setGameVersion(event.target.value)} aria-label={t("version")}>
              <option value="">{t("versionAny")}</option>
              {versions.map((version) => (
                <option key={version} value={version}>
                  {version === own ? t("versionOwn", { version }) : version}
                </option>
              ))}
            </NativeSelect>
            <NativeSelect value={sort} onChange={(event) => setSort(event.target.value as MapSort)} aria-label={t("sort")}>
              {SORTS.map((name) => (
                <option key={name} value={name}>
                  {t(`sorts.${name}`)}
                </option>
              ))}
            </NativeSelect>
          </div>
        </div>
        <div className="flex min-w-0 items-center gap-3">
          <div role="group" aria-label={t("categories")} className="-mx-1 flex min-w-0 flex-1 gap-1 overflow-x-auto px-1 [scrollbar-width:none]">
            {[{ id: null, name: "" }, ...catalog.categories].map(({ id, name }) => (
              <button
                key={id ?? "all"}
                type="button"
                aria-pressed={category === id}
                onClick={() => setCategory(id)}
                className={cn(
                  "shrink-0 rounded-full border px-3 py-1 text-xs font-medium transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50",
                  category === id ? "border-primary/40 bg-primary/10 text-foreground" : "text-muted-foreground hover:text-foreground",
                )}
              >
                {id === null ? t("allCategories") : named(id, name)}
              </button>
            ))}
          </div>
          <p role="status" className="shrink-0 text-xs text-muted-foreground tabular-nums max-md:sr-only">
            {!search.loading && !search.error && `${search.total >= MOST ? t("limited", { total: MOST }) : t("status", { total: search.total })} ${t("source")}`}
          </p>
        </div>
      </div>
      <div className="@container min-h-0 flex-1 p-4 @4xl:overflow-y-auto">
        {search.hits.length === 0 && !search.loading ? (
          <Empty>
            <EmptyHeader>
              <EmptyMedia variant="icon">{search.error ? <CloudOff /> : <MapPinOff />}</EmptyMedia>
              <EmptyTitle>{search.error ? t("failed") : t("emptyTitle")}</EmptyTitle>
              <EmptyDescription>{search.error ?? (gameVersion ? t("emptyVersion") : t("emptyText"))}</EmptyDescription>
            </EmptyHeader>
            {!search.error && gameVersion && (
              <EmptyContent>
                <Button size="sm" variant="outline" onClick={() => setGameVersion("")}>
                  {t("showAny")}
                </Button>
              </EmptyContent>
            )}
          </Empty>
        ) : (
          <div className={cn("grid grid-cols-2 gap-3 transition-opacity @3xl:grid-cols-3 @5xl:grid-cols-4", search.loading && "opacity-70")}>
            {search.hits.map((map) => (
              <MapCard key={map.project} map={map} gameVersion={gameVersion} here={here.has(String(map.project))} installing={job?.project === String(map.project)} onOpen={setOpened} />
            ))}
          </div>
        )}
        <div ref={sentinel} className="flex min-h-10 items-center justify-center pt-3 text-sm text-muted-foreground">
          {search.loading ? (
            <span className="flex items-center gap-2">
              <CubeSpinner /> {t("loading")}
            </span>
          ) : search.error ? (
            <Button variant="outline" size="sm" onClick={search.retry}>
              {search.hits.length > 0 ? t("more") : retry}
            </Button>
          ) : (
            search.done && search.hits.length > 0 && t("end")
          )}
        </div>
      </div>
      <MapDialog serverId={server.id} gameVersion={own} state={state} busy={job !== null} target={opened} onClose={() => setOpened(null)} onStarted={onStarted} onImport={onImport} />
    </section>
  );
}
