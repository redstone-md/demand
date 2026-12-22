import type { GameChoice } from "@volt/api";
import { Search } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useTranslations } from "use-intl";

import { GameBanner } from "@/components/games/game-art";
import { artUrl } from "@/components/games/game-art";
import { Tilt } from "@/components/motion/tilt";
import { Input } from "@/components/ui/input";

import { useDraft } from "../draft";
import { Footer } from "../footer";
import { Frame } from "../frame";
import { NewServer } from "./new-server";
import type { StepProps } from "./step-props";

/** What most people come for, in this order; the search finds the rest. */
const POPULAR = [/^minecraft$/i, /^valheim$/i, /^terraria$/i, /^palworld$/i, /^project zomboid$/i, /^rust$/i, /^don't starve/i, /^satisfactory$/i, /^enshrouded$/i, /^factorio$/i, /^7 days/i, /^counter-strike 2$/i];
const SHOWN = 12;

/** Picks the game of the first server, then names it. */
export function FirstServerStep({ wizard, header, go }: StepProps) {
  const t = useTranslations("setup.server");
  const [query, setQuery] = useState("");
  const { draft, keep, loaded } = useDraft("server", { game: "", name: "" });
  const { games, server } = wizard;
  // Created just now, or before a reload: this page is done.
  useEffect(() => {
    if (server) go("done");
  }, [server?.id]);

  const popular = useMemo(() => {
    const first = POPULAR.flatMap((name) => games.find((game) => name.test(game.name)) ?? []);
    return [...first, ...games.filter((game) => !first.includes(game))].slice(0, SHOWN);
  }, [games]);
  const wanted = query.trim().toLowerCase();
  const found = wanted ? games.filter((game) => game.name.toLowerCase().includes(wanted)).slice(0, 2 * SHOWN) : popular;
  const picked = loaded ? games.find((game) => game.id === draft.game) : undefined;

  if (picked) {
    return (
      <NewServer
        key={picked.id}
        game={picked}
        name={draft.name}
        onName={(name) => keep({ name })}
        machines={wizard.machines}
        header={header}
        onBack={() => keep({ game: "", name: "" })}
      />
    );
  }
  return (
    <Frame
      id="games"
      title={t("title")}
      text={t("text")}
      header={header}
      scene={{ picture: "forest", state: "busy" }}
      stage={<Fan games={popular} />}
      footer={<Footer onBack={() => go("extras")} onNext={() => go("done")} skips />}
    >
      <div data-part="" className="grid gap-4">
        <div role="search" className="relative">
          <Search className="pointer-events-none absolute top-1/2 left-4 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <Input type="search" value={query} onChange={(event) => setQuery(event.target.value)} placeholder={t("search", { count: games.length })} aria-label={t("search", { count: games.length })} className="h-11 rounded-full pl-10" />
        </div>
        {found.length === 0 ? (
          <p role="status" className="text-sm text-muted-foreground">
            {t("nothing")}
          </p>
        ) : (
          <ul className="grid grid-cols-3 gap-3 @lg:grid-cols-4">
            {found.map((game) => (
              <li key={game.id}>
                <Cover game={game} onPick={() => keep({ game: game.id, name: t("defaultName", { game: game.name }) })} />
              </li>
            ))}
          </ul>
        )}
      </div>
    </Frame>
  );
}

function Cover({ game, onPick }: { game: GameChoice; onPick: () => void }) {
  return (
    <Tilt className="rounded-xl">
      <button type="button" onClick={onPick} className="block w-full rounded-xl text-left outline-none focus-visible:ring-[3px] focus-visible:ring-ring">
        <GameBanner slot="cover" name={game.name} seed={game.id} art={game.art} className="flex aspect-[3/4] items-end rounded-xl border">
          <span aria-hidden="true" className="absolute inset-x-0 bottom-0 -z-10 h-1/2 bg-linear-to-t from-black/90 to-transparent" />
          <span className="line-clamp-2 p-2 text-xs leading-tight font-semibold text-white @4xl/setup:p-2.5 @4xl/setup:text-sm">{game.name}</span>
        </GameBanner>
      </button>
    </Tilt>
  );
}

/** Three covers held like cards. */
function Fan({ games }: { games: GameChoice[] }) {
  const hand = games.filter((game) => artUrl({ ...game, seed: game.id }, "cover")).slice(0, 3);
  return (
    <div aria-hidden="true" className="flex h-full items-center justify-center">
      {hand.map((game, index) => (
        <span
          key={game.id}
          style={{ rotate: `${(index - 1) * 10}deg`, translate: `0 ${Math.abs(index - 1) * 8}%` }}
          className="-mx-4 h-[95%] w-auto shrink-0 @4xl/setup:-mx-8 @4xl/setup:h-[22rem]"
        >
          <GameBanner slot="cover" name={game.name} seed={game.id} art={game.art} className="aspect-[2/3] h-full rounded-xl border border-white/20 shadow-2xl @4xl/setup:rounded-2xl" />
        </span>
      ))}
    </div>
  );
}
