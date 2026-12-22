import type { ReactNode } from "react";

import { GameBanner, GameIcon, type GameArtSource } from "@/components/games/game-art";

interface BannerHeaderProps {
  /** The artwork: a game's, or a server's own. */
  game: GameArtSource;
  title: string;
  subtitle?: ReactNode;
  /** Badges after the title, such as a state. */
  badges?: ReactNode;
  /** Buttons at the right of the title row. */
  actions?: ReactNode;
  /** Summary, facts or tabs under the title row. */
  children?: ReactNode;
}

/** A page header in a game's colours: the artwork behind the icon, title and buttons, and whatever follows below. */
export function BannerHeader(props: BannerHeaderProps) {
  const { game, title, subtitle, badges, actions, children } = props;
  return (
    <header data-reveal className="shrink-0 overflow-hidden rounded-2xl border bg-card">
      <GameBanner {...game} className="flex min-h-44 flex-col justify-end roomy:@3xl:min-h-56" imageClassName="object-[50%_35%]">
        {/* The card's colour fades in from below, so the text reads on any picture. */}
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-t from-card via-card/55 via-45% to-transparent" />
        <div className="flex flex-wrap items-center gap-x-4 gap-y-3 px-4 pt-14 pb-4 @xl:px-5">
          <GameIcon {...game} className="size-16 rounded-2xl shadow-lg ring-1 ring-white/10 @3xl:size-20" />
          <div className="min-w-0 flex-1 basis-40 space-y-0.5">
            <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
              <h1 className="min-w-0 truncate text-2xl font-semibold tracking-tight @3xl:text-3xl" title={title}>
                {title}
              </h1>
              {badges}
            </div>
            {subtitle && <div className="line-clamp-2 text-sm text-foreground/75">{subtitle}</div>}
          </div>
          {actions && <div className="flex flex-wrap gap-2 @max-xl:w-full">{actions}</div>}
        </div>
      </GameBanner>
      {children && <div className="flex flex-col gap-4 px-4 @xl:px-5">{children}</div>}
    </header>
  );
}
