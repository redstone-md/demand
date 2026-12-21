import type { LibraryServer } from "@volt/api";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { GameIcon } from "@/components/games/game-art";
import { StartHintLine } from "@/components/libraries/start-hint-line";
import { useStartHint } from "@/components/libraries/use-start-hint";
import { formatMemory } from "@/components/servers/memory";
import { PowerButtons } from "@/components/servers/power-buttons";
import { isTransitional, RunBadge, runLabel } from "@/components/servers/run-badge";

/** A server of a library: its state, its power buttons, and what a start of it would do to the others. */
export function LibraryServerRow({ entry }: { entry: LibraryServer }) {
  const t = useTranslations("dashboard.servers");
  const { server, start, swap } = entry;
  const label = runLabel(server);
  const hint = useStartHint()(server.name, start, swap, label === "online" || isTransitional(label));
  return (
    <li className="grid min-w-0 gap-3 py-4 first:pt-0 last:pb-0 @2xl:grid-cols-[minmax(0,1fr)_auto] @2xl:items-center">
      <div className="flex min-w-0 items-center gap-3">
        <GameIcon name={server.eggName} seed={server.eggId} className="rounded-lg" />
        <div className="min-w-0 flex-1">
          <Link href={`/servers/${server.id}`} className="block truncate text-sm font-medium underline-offset-4 hover:underline">
            {server.name}
          </Link>
          <p className="truncate text-xs text-muted-foreground">
            {server.eggName} · {formatMemory(server.memoryMb)}
            {server.players && ` · ${t("players", { count: server.players.online })}`}
          </p>
        </div>
        <RunBadge server={server} />
      </div>
      <PowerButtons server={server} blocked={hint?.blocked} />
      {hint && <StartHintLine hint={hint} className="@2xl:col-span-2" />}
    </li>
  );
}
