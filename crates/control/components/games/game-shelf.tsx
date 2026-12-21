import type { EggSummary } from "@volt/api";
import { useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { GameCover } from "@/components/games/game-cover";
import { GENRES, genreOf, type Genre } from "@/components/games/genres";
import { Flip, gsap, motionAllowed } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

interface GameShelfProps {
  eggs: EggSummary[];
  href: (egg: EggSummary) => string;
  detail?: (egg: EggSummary) => string;
  badge?: (egg: EggSummary) => ReactNode;
  corner?: (egg: EggSummary) => ReactNode;
  /** Beside the genre chips, such as a search field. */
  controls?: ReactNode;
}

/** The library: covers on a grid with chips by genre; boxes glide to their new places when a chip is picked. */
export function GameShelf({ eggs, href, detail, badge, corner, controls }: GameShelfProps) {
  const t = useTranslations("games.genres");
  const [genre, setGenre] = useState<Genre | null>(null);
  const grid = useRef<HTMLUListElement>(null);
  const before = useRef<Flip.FlipState | null>(null);
  const counts = new Map<Genre, number>();
  for (const egg of eggs) counts.set(genreOf(egg.name), (counts.get(genreOf(egg.name)) ?? 0) + 1);
  // A search can leave the picked shelf empty; then every result shows.
  const shown = genre && counts.has(genre) ? genre : null;

  const pick = (next: Genre | null) => {
    if (grid.current && motionAllowed()) before.current = Flip.getState(grid.current.querySelectorAll("[data-flip-id]"));
    setGenre(next);
  };
  useLayoutEffect(() => {
    const state = before.current;
    before.current = null;
    if (!state || !grid.current) return;
    const flip = Flip.from(state, {
      targets: grid.current.querySelectorAll("[data-flip-id]"),
      duration: 0.5,
      ease: "power3.inOut",
      stagger: 0.012,
      absoluteOnLeave: true,
      onEnter: (items) => gsap.fromTo(items, { autoAlpha: 0, scale: 0.9 }, { autoAlpha: 1, scale: 1, duration: 0.35, clearProps: "opacity,visibility,transform" }),
    });
    return () => {
      flip.progress(1).kill();
    };
  }, [shown]);

  const chip = (id: Genre | null, label: string, count: number, icon?: ReactNode) => (
    <button
      key={id ?? "all"}
      type="button"
      aria-pressed={shown === id}
      onClick={() => pick(id)}
      className={cn(
        "flex shrink-0 items-center gap-2 rounded-full border px-3.5 py-1.5 text-sm font-medium transition-colors focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none [&_svg]:size-4",
        shown === id ? "border-primary bg-primary text-primary-foreground" : "bg-card text-muted-foreground hover:text-foreground",
      )}
    >
      {icon}
      {label}
      <span className="text-xs tabular-nums opacity-70">{count}</span>
    </button>
  );
  return (
    <div className="grid gap-5">
      <div data-reveal className="flex flex-wrap items-center gap-3">
        {controls}
        <div role="group" aria-label={t("label")} className="flex min-w-0 flex-wrap gap-2">
          {chip(null, t("all"), eggs.length)}
          {GENRES.filter(({ id }) => counts.has(id)).map(({ id, icon: Icon }) =>
            chip(id, t(id), counts.get(id) ?? 0, <Icon aria-hidden="true" />),
          )}
        </div>
      </div>
      <ul
        ref={grid}
        data-reveal-group
        className="grid grid-cols-2 gap-3.5 @xl:grid-cols-3 @2xl:grid-cols-4 @4xl:grid-cols-5 @6xl:grid-cols-6"
      >
        {eggs
          .filter((egg) => !shown || genreOf(egg.name) === shown)
          .map((egg) => (
            <li key={egg.id} data-flip-id={egg.id} className="min-w-0">
              <GameCover egg={egg} href={href(egg)} detail={detail?.(egg)} badge={badge?.(egg)} corner={corner?.(egg)} />
            </li>
          ))}
      </ul>
    </div>
  );
}
