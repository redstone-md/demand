import { useEffect, useState } from "react";

/** The current Unix millisecond time, renewed every `ms`; `null` until mounted, so the server render
 * and the first browser render agree. */
export function useNow(ms = 1000): number | null {
  const [now, setNow] = useState<number | null>(null);
  useEffect(() => {
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), ms);
    return () => clearInterval(timer);
  }, [ms]);
  return now;
}
