import { searchMaps, type MapHit, type MapSort } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";

import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

export interface MapFilters {
  query: string;
  category: number | null;
  /** Empty for any version. */
  gameVersion: string;
  sort: MapSort;
}

/** Wait after typing before searching. */
const DEBOUNCE_MS = 350;

/** The catalogue in pages: the first on every change of the filters, the next on demand. */
export function useMapSearch(serverId: string, filters: MapFilters | null) {
  const actionMessage = useActionMessage();
  const [hits, setHits] = useState<MapHit[]>([]);
  const [total, setTotal] = useState(0);
  const [offset, setOffset] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string>();
  const ticket = useRef(0);
  const { query, category, gameVersion, sort } = filters ?? { query: "", category: null, gameVersion: "", sort: "popularity" as const };
  const ready = filters !== null;

  const load = useCallback(
    async (from: number) => {
      const mine = ++ticket.current;
      setLoading(true);
      setError(undefined);
      try {
        const found = await searchMaps({ id: serverId, query: query.trim(), category, gameVersion, sort, offset: from });
        if (mine !== ticket.current) return;
        // A map that moved to the next page meanwhile is not shown twice.
        setHits((current) => (from === 0 ? found.hits : [...current, ...found.hits.filter((hit) => current.every((known) => known.project !== hit.project))]));
        setTotal(found.hits.length === 0 ? from : found.total);
        setOffset(from + found.hits.length);
      } catch (failure) {
        if (mine === ticket.current) setError(actionMessage(failure));
      } finally {
        if (mine === ticket.current) setLoading(false);
      }
    },
    [serverId, query, category, gameVersion, sort, actionMessage],
  );

  // The found pages stay while the catalogue is out of sight; only another search starts over.
  const searched = useRef<typeof load>(undefined);
  useEffect(() => {
    if (!ready || searched.current === load) return;
    const timer = setTimeout(
      () => {
        searched.current = load;
        void load(0);
      },
      searched.current ? DEBOUNCE_MS : 0,
    );
    return () => clearTimeout(timer);
  }, [ready, load]);

  const more = useCallback(() => {
    if (!loading && !error && offset < total) void load(offset);
  }, [loading, error, offset, total, load]);
  return { hits, total, loading, error, more, done: offset >= total && !loading && !error, retry: () => void load(offset === total ? 0 : offset) };
}
