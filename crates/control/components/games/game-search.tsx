import { Search } from "lucide-react";
import { useEffect, useRef } from "react";
import { useRouter } from "volt-rs/navigation";

import { Input } from "@/components/ui/input";

/** Wait after the last key before the list reloads. */
const PAUSE_MS = 250;

/** A search field that filters the list while the reader types; without JavaScript, Enter submits it. */
export function GameSearch({ query, path, label }: { query: string; path: string; label: string }) {
  const router = useRouter();
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const search = (text: string) => {
    clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      const q = text.trim();
      router.replace(q ? `${path}?${new URLSearchParams({ q })}` : path);
    }, PAUSE_MS);
  };
  return (
    <form method="get" role="search" className="relative w-full @xl:w-80">
      <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
      <Input
        type="search"
        name="q"
        defaultValue={query}
        onChange={(event) => search(event.target.value)}
        placeholder={label}
        aria-label={label}
        className="rounded-full pl-9"
      />
    </form>
  );
}
