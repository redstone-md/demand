import { powerServer, type ServerView, type StartHint } from "@volt/api";
import { ArrowRight, MemoryStick, Play, Users } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { GameBanner, GameIcon } from "@/components/games/game-art";
import { StartHintLine } from "@/components/room/start-hint-line";
import { useStartHint } from "@/components/room/use-start-hint";
import { formatMemory } from "@/components/servers/memory";
import { RunBadge, runLabel } from "@/components/servers/run-badge";
import { SleepCountdown } from "@/components/servers/sleep-countdown";
import { OwnerBadge } from "@/components/team/owner-badge";
import { Button } from "@/components/ui/button";

/** One server in the list: its artwork with the name on it, who plays, and a Start button while it sleeps. The card opens it. */
export function ServerCard({ server, hint }: { server: ServerView; hint?: StartHint }) {
  const t = useTranslations("servers");
  const label = runLabel(server);
  const game = { name: server.eggName, seed: server.eggId, art: server.art };
  const startable = (label === "offline" || label === "failed") && server.capabilities.includes("server.power");
  const line = useStartHint();
  const said = hint && (startable || label === "waking") ? line(server.name, hint, label === "waking") : null;
  return (
    <li className="group relative flex min-w-0 flex-col overflow-hidden rounded-2xl border bg-card shadow-sm transition-[border-color,box-shadow] duration-300 focus-within:ring-[3px] focus-within:ring-ring/50 hover:border-primary/50 hover:shadow-xl motion-reduce:transition-none">
      <GameBanner
        {...game}
        className="flex h-40 flex-col justify-between p-4"
        imageClassName={`transition-[scale,filter] duration-500 ease-out group-hover:scale-105 motion-reduce:transition-none motion-reduce:group-hover:scale-100 ${label === "online" ? "" : "saturate-[0.65]"}`}
      >
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-t from-card via-card/45 via-40% to-transparent" />
        <div className="flex flex-wrap gap-1.5">
          <RunBadge server={server} />
          <OwnerBadge owner={server.owner} className="bg-background/70" />
        </div>
        <div className="flex items-center gap-3">
          <GameIcon {...game} className="size-12 shadow-lg ring-1 ring-white/10" />
          <div className="min-w-0">
            <h2 className="truncate text-lg leading-tight font-semibold">
              {/* The link covers the card; the Start button sits above it. */}
              <Link href={`/servers/${server.id}`} className="outline-none after:absolute after:inset-0">
                {server.name}
              </Link>
            </h2>
            <p className="truncate text-sm text-foreground/75">{server.game}</p>
          </div>
        </div>
      </GameBanner>
      {/* Over the last row of the picture: while it grows, a line of it would show below its shade. */}
      <div className="relative -mt-px flex min-h-14 flex-1 items-center gap-4 bg-card px-4 py-2.5 text-sm text-muted-foreground">
        <span className="flex shrink-0 items-center gap-1.5">
          <MemoryStick className="size-4" aria-hidden="true" />
          {formatMemory(server.memoryMb)}
        </span>
        {server.players && (
          <span className="flex min-w-0 items-center gap-1.5 tabular-nums">
            <Users className="size-4 shrink-0" aria-hidden="true" />
            {server.players.max ? `${server.players.online} / ${server.players.max}` : server.players.online}
          </span>
        )}
        <SleepCountdown sleepsAt={server.players?.sleepsAt} className="min-w-0" />
        {startable ? (
          <Form action={powerServer} className="relative z-10 ml-auto">
            <input type="hidden" name="id" value={server.id} />
            <input type="hidden" name="action" value="start" />
            <Button type="submit" size="sm">
              <Play /> {t("detail.start")}
            </Button>
          </Form>
        ) : (
          <ArrowRight className="ml-auto size-4 shrink-0 transition-transform group-hover:translate-x-1 motion-reduce:transition-none" aria-hidden="true" />
        )}
      </div>
      {said && <StartHintLine hint={said} className="border-t px-4 py-2.5" />}
    </li>
  );
}
