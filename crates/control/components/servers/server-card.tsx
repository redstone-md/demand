import type { ServerView } from "@volt/api";
import { Container, MemoryStick } from "lucide-react";
import Link from "volt-rs/link";

import { GameBanner, GameIcon } from "@/components/games/game-art";
import { formatMemory } from "@/components/servers/memory";
import { RunBadge } from "@/components/servers/run-badge";
import { OwnerBadge } from "@/components/team/owner-badge";

/** One server in the list: the game's banner and icon, its name and a short summary; the card opens it. */
export function ServerCard({ server }: { server: ServerView }) {
  const tag = server.image.split(/[/:]/).pop() ?? server.image;
  return (
    <li className="min-w-0">
      <Link
        href={`/servers/${server.id}`}
        className="flex h-full flex-col overflow-hidden rounded-2xl border bg-card transition-colors hover:border-primary/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
      >
        <GameBanner name={server.eggName} seed={server.eggId} className="h-16" />
        <div className="flex flex-1 flex-col gap-3 px-5 pb-4">
          <div className="flex items-end gap-3">
            <GameIcon name={server.eggName} seed={server.eggId} className="-mt-6 size-12 ring-4 ring-card" />
            <div className="ml-auto flex flex-wrap justify-end gap-1.5">
              <OwnerBadge owner={server.owner} />
              <RunBadge server={server} />
            </div>
          </div>
          <div className="min-w-0">
            <h2 className="truncate font-semibold">{server.name}</h2>
            <p className="truncate text-sm text-muted-foreground">{server.eggName}</p>
          </div>
          <div className="mt-auto flex items-center gap-4 border-t pt-3 text-xs text-muted-foreground">
            <span className="flex items-center gap-1.5">
              <MemoryStick className="size-3.5" aria-hidden="true" />
              {formatMemory(server.memoryMb)}
            </span>
            <span className="flex min-w-0 items-center gap-1.5" title={server.image}>
              <Container className="size-3.5 shrink-0" aria-hidden="true" />
              <span className="truncate font-mono">{tag}</span>
            </span>
          </div>
        </div>
      </Link>
    </li>
  );
}
