import type { GameEntry } from "@volt/api";
import type { ReactNode } from "react";
import Link from "volt-rs/link";

import { GameBanner } from "@/components/games/game-art";
import { Tilt } from "@/components/motion/tilt";

interface GameCoverProps {
  game: GameEntry;
  href: string;
  /** A line under the name, such as how many versions it has. */
  detail?: string;
  /** Marks at the top, such as "Imported". */
  badge?: ReactNode;
  /** A control over the cover; it sits above the link. */
  corner?: ReactNode;
}

/** A game as a box on a shelf: its cover, with the name over the lower edge; the whole box is a link. */
export function GameCover({ game, href, detail, badge, corner }: GameCoverProps) {
  return (
    <Tilt className="rounded-2xl">
      <GameBanner
        slot="cover"
        name={game.name}
        seed={game.id}
        art={game.art}
        className="group flex aspect-[2/3] flex-col justify-end rounded-2xl border shadow-md transition-shadow hover:shadow-xl focus-within:ring-[3px] focus-within:ring-ring/50"
        imageClassName="transition-transform duration-500 ease-out group-hover:scale-105 motion-reduce:transition-none motion-reduce:group-hover:scale-100"
      >
        <div aria-hidden="true" className="absolute inset-x-0 bottom-0 -z-10 h-3/5 bg-linear-to-t from-black/90 via-black/55 to-transparent" />
        {badge && <div className="absolute top-2.5 left-2.5">{badge}</div>}
        {corner && <div className="absolute top-2 right-2 z-10">{corner}</div>}
        <div className="p-3.5 text-white">
          <h3 className="line-clamp-2 text-base leading-tight font-semibold text-balance">
            <Link href={href} className="outline-none after:absolute after:inset-0">
              {game.name}
            </Link>
          </h3>
          {detail && <p className="mt-1 truncate text-xs text-white/70">{detail}</p>}
        </div>
      </GameBanner>
    </Tilt>
  );
}
