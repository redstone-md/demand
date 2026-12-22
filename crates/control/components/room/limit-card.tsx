import type { LimitView } from "@volt/api";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { GameIcon } from "@/components/games/game-art";
import { PlacesBar } from "@/components/room/places-bar";
import { RunBadge } from "@/components/servers/run-badge";
import { OwnerBadge } from "@/components/team/owner-badge";

const SHOWN = 4;

/** One limit in the list: how many of its servers run and which they are; the card opens its settings for those who
 * may change it. */
export function LimitCard({ limit }: { limit: LimitView }) {
  const t = useTranslations("room.limits");
  const more = limit.servers.length - SHOWN;
  const frame = "flex h-full flex-col gap-4 rounded-2xl border bg-card p-5";
  const content = (
    <>
      <div className="flex min-w-0 items-center justify-between gap-3">
        <h2 className="min-w-0 truncate font-semibold">{limit.name}</h2>
        <OwnerBadge owner={limit.owner} />
      </div>
      <PlacesBar running={limit.running} max={limit.maxRunning} />
      <ul className="grid gap-2.5">
        {limit.servers.slice(0, SHOWN).map((server) => (
          <li key={server.id} className="flex min-w-0 items-center gap-2.5">
            <GameIcon name={server.eggName} seed={server.eggId} art={server.art} className="size-7 rounded-md text-xs" />
            <span className="min-w-0 flex-1 truncate text-sm">{server.name}</span>
            <RunBadge server={server} />
          </li>
        ))}
      </ul>
      <p className="mt-auto flex justify-between gap-3 border-t pt-3 text-xs text-muted-foreground">
        <span className="min-w-0 truncate">{limit.hidden > 0 ? t("hidden", { count: limit.hidden }) : limit.servers.length > 0 ? t("servers", { count: limit.servers.length }) : t("noServers")}</span>
        {more > 0 && <span className="shrink-0">+{more}</span>}
      </p>
    </>
  );
  return (
    <li className="min-w-0">
      {limit.manage ? (
        <Link
          href={`/machines/limits/${limit.id}`}
          className={`${frame} transition-colors hover:border-primary/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none`}
        >
          {content}
        </Link>
      ) : (
        <div className={frame}>{content}</div>
      )}
    </li>
  );
}
