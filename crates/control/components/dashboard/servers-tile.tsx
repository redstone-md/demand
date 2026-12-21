import type { ServerView } from "@volt/api";
import { Boxes } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile } from "@/components/app/bento-tile";
import { GameIcon } from "@/components/games/game-art";
import { formatMemory } from "@/components/servers/memory";
import { isTransitional, RunBadge, runLabel } from "@/components/servers/run-badge";

const SHOWN = 6;

/** Running servers first, then busy and failed ones, then the rest in their given order. */
function rank(server: ServerView): number {
  const label = runLabel(server);
  if (label === "online") return 0;
  return isTransitional(label) || label === "failed" ? 1 : 2;
}

/** The servers that matter now, one row each: game, name, players and state. */
export function ServersTile({ servers, className }: { servers: ServerView[]; className?: string }) {
  const t = useTranslations("dashboard.servers");
  const shown = [...servers].sort((a, b) => rank(a) - rank(b)).slice(0, SHOWN);
  return (
    <BentoTile title={t("title")} icon={Boxes} action={{ href: "/servers", label: t("action") }} className={className}>
      <ul className="-mx-2 grid gap-1">
        {shown.map((server) => (
          <li key={server.id} className="min-w-0">
            <Link
              href={`/servers/${server.id}`}
              className="flex items-center gap-3 rounded-xl px-2 py-2 transition-colors hover:bg-muted/60 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
            >
              <GameIcon name={server.eggName} seed={server.eggId} className="rounded-lg" />
              <span className="min-w-0 flex-1">
                <span className="block truncate text-sm font-medium">{server.name}</span>
                <span className="block truncate text-xs text-muted-foreground">
                  {server.eggName} · {formatMemory(server.memoryMb)}
                  {server.players && ` · ${t("players", { count: server.players.online })}`}
                </span>
              </span>
              <RunBadge server={server} />
            </Link>
          </li>
        ))}
      </ul>
    </BentoTile>
  );
}
