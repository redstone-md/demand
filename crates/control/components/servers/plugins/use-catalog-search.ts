import { searchPlugins, type CatalogHit } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";


export interface CatalogFilters {
  query: string;
  category: string | null;
  sort: string;
  incompatible: boolean;
}

/** Wait after typing before searching. */
const DEBOUNCE_MS = 350;

/** Paged catalog search: the first page on every filter change, the next on demand. */
export function useCatalogSearch(serverId: string, filters: CatalogFilters) {
  const actionMessage = useActionMessage();
  const [hits, setHits] = useState<CatalogHit[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string>();
  const ticket = useRef(0);
  const { query, category, sort, incompatible } = filters;

  const load = useCallback(
    async (next: number) => {
      const mine = ++ticket.current;
      setLoading(true);
      setError(undefined);
      try {
        const result = await searchPlugins({ id: serverId, query: query.trim(), category, sort, page: next, incompatible });
        if (mine !== ticket.current) return;
        setHits((current) => (next === 0 ? result.hits : [...current, ...result.hits]));
        setTotal(result.total);
        setPage(next);
      } catch (failure) {
        if (mine === ticket.current) setError(actionMessage(failure));
      } finally {
        if (mine === ticket.current) setLoading(false);
      }
    },
    [serverId, query, category, sort, incompatible],
  );

  // The found pages stay while the tab is out of sight; only another search starts over.
  const searched = useRef<typeof load>(undefined);
  useEffect(() => {
    if (searched.current === load) return;
    const timer = setTimeout(() => {
      searched.current = load;
      void load(0);
    }, DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [load]);

  const done = hits.length >= total && !loading && !error;
  const more = useCallback(() => {
    if (!loading && hits.length < total) void load(page + 1);
  }, [loading, hits.length, total, load, page]);

  return { hits, total, loading, error, done, more, retry: () => void load(hits.length === 0 ? 0 : page + 1) };
}
