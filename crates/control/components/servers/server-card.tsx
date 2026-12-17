import type { Server } from "@volt/api";
import { Boxes } from "lucide-react";
import Link from "volt-rs/link";

import { formatMemory } from "@/components/servers/memory";
import { StateBadge } from "@/components/servers/state-badge";

/** One server in the list; the whole card opens its page. */
export function ServerCard({ server }: { server: Server }) {
  return (
    <li className="min-w-0">
      <Link
        href={`/servers/${server.id}`}
        className="flex h-full flex-col gap-3 rounded-2xl border bg-card p-5 transition-colors hover:border-primary/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
      >
        <div className="flex items-start gap-3">
          <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-muted" aria-hidden="true">
            <Boxes className="size-5" />
          </span>
          <div className="min-w-0 flex-1">
            <h2 className="truncate font-semibold">{server.name}</h2>
            <p className="truncate text-sm text-muted-foreground">{server.eggName}</p>
          </div>
          <StateBadge state={server.state} />
        </div>
        <div className="mt-auto flex items-center justify-between gap-3 border-t pt-3 text-xs text-muted-foreground">
          <span className="min-w-0 truncate font-mono" title={server.image}>
            {server.image}
          </span>
          <span className="shrink-0">{formatMemory(server.memoryMb)}</span>
        </div>
      </Link>
    </li>
  );
}
