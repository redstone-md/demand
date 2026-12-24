import { searchPacks, type Loader, type PackCard, type PackSource } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";

import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

export interface PackFilters {
  query: string;
  source: PackSource | null;
  category: string | null;
  loader: Loader | null;
  gameVersion: string | null;
  sort: string;
}

/** Wait after typing before searching: the sources count requests. */
const DEBOUNCE_MS = 400;

export const packKey = (pack: Pick<PackCard, "source" | "id">) => `${pack.source}:${pack.id}`;

/** Paged search over the sources: the first page on every change of a filter, the next on demand; nothing without `enabled`. */
export function usePackSearch(filters: PackFilters, enabled: boolean) {
  const actionMessage = useActionMessage();
  const [packs, setPacks] = useState<PackCard[]>([]);
  const [problems, setProblems] = useState<string[]>([]);
  const [page, setPage] = useState(0);
  const [hasMore, setHasMore] = useState(false);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string>();
  const ticket = useRef(0);
  const { query, source, category, loader, gameVersion, sort } = filters;
  const text = query.trim();

  const load = useCallback(
    async (next: number) => {
      const mine = ++ticket.current;
      setLoading(true);
      setError(undefined);
      try {
        const found = await searchPacks({ query: text, source, category, loader, gameVersion, sort, page: next });
        if (mine !== ticket.current) return;
        setPacks((current) => {
          if (next === 0) return found.packs;
          // A pack can move to the next page while the reader is on this one.
          const known = new Set(current.map(packKey));
          return [...current, ...found.packs.filter((pack) => !known.has(packKey(pack)))];
        });
        setProblems(found.problems);
        setHasMore(found.more);
        setPage(next);
      } catch (failure) {
        if (mine !== ticket.current) return;
        if (next === 0) setPacks([]);
        setHasMore(false);
        setError(actionMessage(failure));
      } finally {
        if (mine === ticket.current) setLoading(false);
      }
    },
    [text, source, category, loader, gameVersion, sort],
  );

  const first = useRef(true);
  useEffect(() => {
    if (!enabled) return;
    // What is on screen stays until the answer is there.
    const timer = setTimeout(() => void load(0), first.current ? 0 : DEBOUNCE_MS);
    first.current = false;
    setLoading(true);
    return () => clearTimeout(timer);
  }, [load, enabled]);

  const more = useCallback(() => {
    if (!loading && hasMore) void load(page + 1);
  }, [loading, hasMore, load, page]);

  return { packs, problems, loading, error, more, done: !hasMore && !loading && !error, reload: () => void load(0), retry: () => void load(packs.length ? page + 1 : 0) };
}
