import type { GameCount, ServerSearch } from "@volt/api";
import { Search } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { Input } from "@/components/ui/input";
import { NativeSelect } from "@/components/ui/native-select";
import { cn } from "@/lib/utils";

/** Wait after the last key before the list reloads. */
const PAUSE_MS = 250;
const WHOSE = ["", "own", "others"] as const;
const STATES = ["on", "off", "failed"] as const;

/** The list's address with a search and filters. */
export function serversHref(filter: ServerSearch, page = 1) {
  const params = new URLSearchParams(Object.entries(filter).filter(([, value]) => value));
  if (page > 1) params.set("page", String(page));
  return params.size > 0 ? `/servers?${params}` : "/servers";
}

export const isFiltered = (filter: ServerSearch) => Object.values(filter).some(Boolean);

interface ServerFiltersProps {
  filter: ServerSearch;
  games: GameCount[];
  /** Whether the viewer reaches servers of other accounts. */
  others: boolean;
}

/** Narrows the list of servers as the reader types or picks; without JavaScript, Enter submits it. */
export function ServerFilters({ filter, games, others }: ServerFiltersProps) {
  const t = useTranslations("servers.search");
  const router = useRouter();
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const [chosen, setChosen] = useState(filter);
  // The address the list was last asked for; one that comes from elsewhere, such as Reset, sets the fields anew.
  const asked = useRef(serversHref(filter));
  const address = serversHref(filter);
  useEffect(() => () => clearTimeout(timer.current), []);
  useEffect(() => {
    if (address === asked.current) return;
    if (timer.current !== undefined) return;
    asked.current = address;
    setChosen(filter);
  }, [address, filter]);

  const change = (part: Partial<ServerSearch>, pause = 0) => {
    const next = { ...chosen, ...part };
    setChosen(next);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      timer.current = undefined;
      asked.current = serversHref({ ...next, q: next.q.trim() });
      router.replace(asked.current);
    }, pause);
  };
  return (
    <form method="get" role="search" aria-label={t("label")} onSubmit={(event) => event.preventDefault()} className="grid min-w-0 grid-cols-2 items-center gap-2.5 @3xl:flex">
      <div className="relative col-span-2 min-w-0 @3xl:flex-1">
        <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
        <Input type="search" name="q" value={chosen.q} onChange={(event) => change({ q: event.target.value }, PAUSE_MS)} placeholder={t("field")} aria-label={t("field")} className="h-10 pl-9" />
      </div>
      {others && (
        <div role="radiogroup" aria-label={t("whose.label")} className="col-span-2 grid grid-cols-3 rounded-lg bg-muted p-1 @3xl:w-60">
          {WHOSE.map((whose) => (
            <label
              key={whose}
              className={cn(
                "grid h-8 min-w-0 cursor-pointer place-items-center rounded-md px-2 text-sm font-medium transition-colors has-focus-visible:ring-[3px] has-focus-visible:ring-ring/50",
                chosen.whose === whose ? "bg-background text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground",
              )}
            >
              <input type="radio" name="whose" value={whose} checked={chosen.whose === whose} onChange={() => change({ whose })} className="sr-only" />
              <span className="max-w-full truncate">{t(`whose.${whose || "all"}`)}</span>
            </label>
          ))}
        </div>
      )}
      <div className={cn("min-w-0 @3xl:w-44", games.length < 2 && "@max-3xl:col-span-2")}>
        <NativeSelect name="state" value={chosen.state} onChange={(event) => change({ state: event.target.value })} aria-label={t("states.label")} className="h-10">
          <option value="">{t("states.all")}</option>
          {STATES.map((state) => (
            <option key={state} value={state}>
              {t(`states.${state}`)}
            </option>
          ))}
        </NativeSelect>
      </div>
      {games.length > 1 && (
        <div className="min-w-0 @3xl:w-44">
          <NativeSelect name="game" value={chosen.game} onChange={(event) => change({ game: event.target.value })} aria-label={t("games.label")} className="h-10">
            <option value="">{t("games.all")}</option>
            {games.map(({ name, servers }) => (
              <option key={name} value={name}>
                {`${name} (${servers})`}
              </option>
            ))}
          </NativeSelect>
        </div>
      )}
    </form>
  );
}
