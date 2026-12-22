import type { ReactNode } from "react";

import { GameBanner, GameIcon, type GameArtSource } from "@/components/games/game-art";
import { cn } from "@/lib/utils";

interface BannerHeaderProps {
  /** The artwork: a game's, or a server's own. */
  game: GameArtSource;
  title: string;
  subtitle?: ReactNode;
  /** Badges after the title, such as a state. */
  badges?: ReactNode;
  /** Buttons at the right of the title row. */
  actions?: ReactNode;
  /** `bar` is one row over the artwork, for pages whose content needs the height; `hero` shows the artwork. */
  size?: "bar" | "hero";
  /** A control in the corner of the artwork, such as the button that changes it. */
  corner?: ReactNode;
  /** One more line under the subtitle, such as the address of a server. */
  below?: ReactNode;
  /** Summary, facts or tabs under the title row. */
  children?: ReactNode;
}

/** A page header in a game's colours: the artwork behind the icon, title and buttons, and whatever follows below. */
export function BannerHeader(props: BannerHeaderProps) {
  const { game, title, subtitle, badges, actions, size = "hero", corner, below, children } = props;
  const hero = size === "hero";
  return (
    <header data-reveal="frame" className="shrink-0 overflow-hidden rounded-2xl border bg-card">
      <GameBanner {...game} className={cn("flex flex-col justify-end", hero && "min-h-44 roomy:@3xl:min-h-56")} imageClassName="object-[50%_35%]">
        {/* The card's colour fades in from below and from the left, so the text reads on any picture. */}
        <div
          aria-hidden="true"
          className={cn(
            "absolute inset-0 -z-10",
            hero
              ? "bg-linear-to-t from-card via-card/55 via-45% to-transparent"
              : "bg-linear-to-r from-card via-card/85 to-card/35",
          )}
        />
        {corner && <div className="absolute top-3 right-3">{corner}</div>}
        <div className={cn("flex flex-wrap items-center gap-x-4 gap-y-3 px-4 @xl:px-5", hero ? "pt-14 pb-4" : "py-3")}>
          <GameIcon {...game} className={cn("shadow-lg ring-1 ring-white/10", hero ? "size-16 rounded-2xl @3xl:size-20" : "size-12")} />
          <div className="min-w-0 flex-1 basis-40 space-y-0.5">
            <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
              <h1 className={cn("min-w-0 truncate font-semibold tracking-tight", hero ? "text-2xl @3xl:text-3xl" : "text-xl")} title={title}>
                {title}
              </h1>
              {badges}
            </div>
            {subtitle && <div className="line-clamp-2 text-sm text-foreground/75">{subtitle}</div>}
            {below && <div className="pt-2">{below}</div>}
          </div>
          {actions && <div className="flex flex-wrap gap-2 @max-xl:w-full">{actions}</div>}
        </div>
      </GameBanner>
      {children && <div className="flex flex-col gap-4 px-4 @xl:px-5">{children}</div>}
    </header>
  );
}
