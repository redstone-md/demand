import type { LibraryView } from "@volt/api";
import { Cpu } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { PlacesBar } from "@/components/libraries/places-bar";
import { GameIcon } from "@/components/games/game-art";
import { RunBadge } from "@/components/servers/run-badge";
import { OwnerBadge } from "@/components/team/owner-badge";

const SHOWN = 4;

/** One library in the list: its places, its first servers with their state, and its machine; the card opens it. */
export function LibraryCard({ library }: { library: LibraryView }) {
  const t = useTranslations("libraries");
  const more = library.servers.length + library.hidden - Math.min(library.servers.length, SHOWN);
  return (
    <li className="min-w-0">
      <Link
        href={`/libraries/${library.id}`}
        className="flex h-full flex-col gap-4 rounded-2xl border bg-card p-5 transition-colors hover:border-primary/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
      >
        <div className="flex min-w-0 items-center justify-between gap-3">
          <h2 className="min-w-0 truncate font-semibold">{library.name}</h2>
          <OwnerBadge owner={library.owner} />
        </div>
        <PlacesBar running={library.running} max={library.maxRunning} />
        <ul className="grid gap-2.5">
          {library.servers.slice(0, SHOWN).map(({ server }) => (
            <li key={server.id} className="flex min-w-0 items-center gap-2.5">
              <GameIcon name={server.eggName} seed={server.eggId} art={server.art} className="size-7 rounded-md text-xs" />
              <span className="min-w-0 flex-1 truncate text-sm">{server.name}</span>
              <RunBadge server={server} />
            </li>
          ))}
        </ul>
        <div className="mt-auto flex min-w-0 items-center justify-between gap-3 border-t pt-3 text-xs text-muted-foreground">
          <span className="flex min-w-0 items-center gap-1.5">
            <Cpu className="size-3.5 shrink-0" aria-hidden="true" />
            <span className="truncate">
              {library.machine
                ? t(library.machine.online ? "onMachine" : "machineOffline", { machine: library.machine.name })
                : t("anyMachine")}
            </span>
          </span>
          <span className="shrink-0">
            {more > 0 ? `+${more}` : t("servers", { count: library.servers.length + library.hidden })}
          </span>
        </div>
      </Link>
    </li>
  );
}
