import { useEffect, useState } from "react";

/**
 * What was typed on a page of the setup, kept in this tab until it is sent: a reload or another language loses
 * nothing. Never for passwords and keys. `loaded` turns true once the kept text is back.
 */
export function useDraft<T extends Record<string, string>>(key: string, empty: T) {
  const [draft, setDraft] = useState(empty);
  const [loaded, setLoaded] = useState(false);
  const place = `demand-setup-${key}`;
  useEffect(() => {
    try {
      setDraft({ ...empty, ...(JSON.parse(sessionStorage.getItem(place) ?? "{}") as Partial<T>) });
    } catch {
      // Storage is off or damaged: start empty.
    }
    setLoaded(true);
    // The empty draft is only a start.
  }, [place]);
  const keep = (part: Partial<T>) =>
    setDraft((now) => {
      const next = { ...now, ...part };
      try {
        sessionStorage.setItem(place, JSON.stringify(next));
      } catch {
        // Kept in memory only.
      }
      return next;
    });
  return { draft, keep, loaded };
}
