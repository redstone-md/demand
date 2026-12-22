import { packVersions, type PackSource, type PackVersion } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";

import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** The versions of a pack, newest first, a page at a time; nothing is asked until `project` is set. */
export function usePackVersions(source?: PackSource, project?: string) {
  const actionMessage = useActionMessage();
  const [versions, setVersions] = useState<PackVersion[]>();
  const [hasMore, setHasMore] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string>();
  const page = useRef(0);
  const ticket = useRef(0);

  const load = useCallback(
    async (next: number) => {
      if (!source || !project) return;
      const mine = ++ticket.current;
      setLoading(true);
      setError(undefined);
      try {
        const found = await packVersions({ source, project, page: next });
        if (mine !== ticket.current) return;
        page.current = next;
        setVersions((current) => (next === 0 ? found.versions : [...(current ?? []), ...found.versions]));
        setHasMore(found.more);
      } catch (failure) {
        if (mine === ticket.current) setError(actionMessage(failure));
      } finally {
        if (mine === ticket.current) setLoading(false);
      }
    },
    [source, project],
  );
  useEffect(() => {
    setVersions(undefined);
    setHasMore(false);
    void load(0);
    return () => void ticket.current++;
  }, [load]);

  return { versions, hasMore, loading, error, more: () => void load(page.current + 1), retry: () => void load(versions ? page.current + 1 : 0) };
}
