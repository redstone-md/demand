import type { ServerView } from "@volt/api";
import { useTranslations } from "use-intl";

import { GameBanner } from "@/components/games/game-art";
import { ArtButton } from "@/components/servers/art/art-button";
import { formatMemory } from "@/components/servers/memory";
import { ConnectBar } from "@/components/servers/overview/connect-bar";
import { PowerButtons } from "@/components/servers/power-buttons";
import { RunBadge } from "@/components/servers/run-badge";
import { OwnerBadge } from "@/components/team/owner-badge";
import { sceneState } from "@/components/scene/server-state";

/** A server's name, state, address and power buttons over its artwork; the same on every tab. */
export function ServerHeader({ server, voice }: { server: ServerView; voice: boolean }) {
  const t = useTranslations("servers.detail");
  const facts = [server.game, formatMemory(server.memoryMb)];
  if (server.players) facts.push(t(voice ? "peopleNow" : "playersNow", { online: server.players.online, max: server.players.max ?? 0 }));
  return (
    <header data-reveal className="shrink-0 overflow-hidden rounded-2xl border bg-card">
      <GameBanner name={server.eggName} seed={server.eggId} art={server.art} live={sceneState(server)} className="roomy:md:pt-10" imageClassName="object-[50%_40%]">
        {/* The card's colour fades in from below and from the left, so the text reads on any picture. */}
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-t from-card via-card/60 to-card/10" />
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-r from-card/85 via-card/30 to-transparent" />
        <div className="flex flex-wrap items-center gap-x-4 gap-y-3 p-4 @xl:px-5">
          <ArtButton server={server} />
          <div className="min-w-0 flex-1 basis-40 space-y-1">
            <div className="flex flex-wrap items-center gap-x-2.5 gap-y-1">
              <h1 className="min-w-0 truncate text-xl font-semibold tracking-tight @3xl:text-2xl" title={server.name}>
                {server.name}
              </h1>
              <RunBadge server={server} />
              <OwnerBadge owner={server.owner} className="bg-background/70" />
            </div>
            <p className="line-clamp-2 text-sm text-foreground/75">{facts.join(" · ")}</p>
          </div>
          <div className="flex flex-wrap items-center gap-2 @max-3xl:w-full">
            <ConnectBar server={server} />
            <PowerButtons server={server} />
          </div>
        </div>
      </GameBanner>
    </header>
  );
}
