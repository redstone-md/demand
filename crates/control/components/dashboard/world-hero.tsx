import type { ServerView } from "@volt/api";
import { useMemo, type ReactNode } from "react";

import { rank } from "@/components/dashboard/servers-shelf";
import { serverIsland } from "@/components/world/server-island";
import type { WorldIsland } from "@/components/world/types";
import { World } from "@/components/world/world";
import { cn } from "@/lib/utils";

const SHOWN = 6;

/** What a new account sees: the first server, still being put together. */
const FIRST: WorldIsland[] = [{ id: "first", game: "Minecraft", seed: "first", state: "busy" }];

interface WorldHeroProps {
  title: string;
  lead: string;
  servers: ServerView[];
  /** The page's main buttons. */
  children: ReactNode;
}

/** The overview's header: the greeting and main buttons beside the account's servers as floating islands. */
export function WorldHero({ title, lead, servers, children }: WorldHeroProps) {
  const islands = useMemo(() => (servers.length ? [...servers].sort((a, b) => rank(a) - rank(b)).slice(0, SHOWN).map(serverIsland) : FIRST), [servers]);
  return (
    <header data-reveal className="relative isolate overflow-hidden rounded-2xl border bg-background">
      <div className={cn("flex flex-col @3xl:justify-end", islands.length > 3 ? "@3xl:min-h-92" : "@3xl:min-h-80")}>
        <div className="z-10 grid gap-5 p-5 @xl:p-6 @3xl:max-w-[36%] @3xl:pr-0">
          <div className="grid gap-1.5">
            <h1 className="text-2xl font-semibold tracking-tight text-balance @3xl:text-3xl">{title}</h1>
            <p className="max-w-md text-sm leading-relaxed text-pretty text-muted-foreground">{lead}</p>
          </div>
          <div className="flex flex-wrap gap-2">{children}</div>
        </div>
        <World islands={islands} className={cn("@3xl:absolute @3xl:inset-y-0 @3xl:right-0 @3xl:left-[34%] @3xl:h-auto", islands.length > 3 ? "h-64" : "h-60")} />
      </div>
    </header>
  );
}
