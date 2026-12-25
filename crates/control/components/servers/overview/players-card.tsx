import type { ServerView } from "@volt/api";
import { ArrowUpRight, Users } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Ticker } from "@/components/motion/ticker";
import { PlayerHead } from "@/components/servers/players/player-head";
import { runLabel } from "@/components/servers/run-badge";
import { SleepCountdown } from "@/components/servers/sleep-countdown";

const SHOWN = 6;

/** Who plays now, as a large number and the names, or when the empty server goes to sleep. */
export function PlayersCard({ server, voice }: { server: ServerView; voice: boolean }) {
  const t = useTranslations("servers.overview");
  const { players } = server;
  const page = `/servers/${server.id}/${voice ? "voice" : "players"}`;
  const online = runLabel(server) === "online";
  const names = players?.names ?? [];
  const more = (players?.online ?? 0) - Math.min(names.length, SHOWN);
  return (
    <section data-reveal className="group relative flex shrink-0 flex-col gap-3 rounded-2xl border bg-card p-5 transition-colors focus-within:ring-[3px] focus-within:ring-ring/50 hover:border-primary/50">
      <header className="flex items-center gap-2 text-sm text-muted-foreground">
        <Users className="size-4" aria-hidden="true" />
        <h2>
          <Link href={page} className="outline-none after:absolute after:inset-0">
            {t(voice ? "people" : "players")}
          </Link>
        </h2>
        <ArrowUpRight className="ml-auto size-4 transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5 motion-reduce:transition-none" aria-hidden="true" />
      </header>
      <p className="flex items-baseline gap-1.5 text-4xl font-semibold tracking-tight tabular-nums">
        {online && players ? <Ticker value={String(players.online)} /> : online ? "—" : "0"}
        {online && players?.max ? <span className="text-lg font-normal text-muted-foreground">/ {players.max}</span> : null}
      </p>
      {names.length > 0 ? (
        <ul className="flex flex-wrap gap-1.5">
          {names.slice(0, SHOWN).map((name) => (
            <li key={name} className="relative max-w-full">
              {/* Above the card's own link, so the head sees the pointer; the keyboard needs only that one. */}
              <Link href={page} tabIndex={-1} data-gaze className="flex items-center gap-2 rounded-lg border bg-muted/40 py-1 pr-2.5 pl-1 text-xs font-medium">
                <PlayerHead name={name} size={24} look="hover" />
                <span className="truncate">{name}</span>
              </Link>
            </li>
          ))}
          {more > 0 && <li className="px-1.5 py-1 text-xs text-muted-foreground">+{more}</li>}
        </ul>
      ) : online && players?.sleepsAt ? (
        <SleepCountdown sleepsAt={players.sleepsAt} />
      ) : (
        <p className="text-sm text-muted-foreground">{online ? (players ? t(players.online ? "nameless" : voice ? "nobodyHere" : "nobody") : t("uncounted")) : t("asleep")}</p>
      )}
    </section>
  );
}
