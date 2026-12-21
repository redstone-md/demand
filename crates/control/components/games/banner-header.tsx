import type { ReactNode } from "react";

import { GameBanner, GameIcon } from "@/components/games/game-art";
import { cn } from "@/lib/utils";

interface BannerHeaderProps {
  /** The game's name and egg id, which pick the artwork. */
  game: { name: string; seed: string };
  title: string;
  subtitle?: string;
  /** Badges after the title, such as a state. */
  badges?: ReactNode;
  /** Buttons at the right of the title row. */
  actions?: ReactNode;
  /** `lg` for a page's own subject (a server, a game); `sm` for a step such as a form. */
  size?: "sm" | "lg";
  /** Summary, facts or tabs under the title row. */
  children?: ReactNode;
}

/** A page header in a game's colours: banner, overlapping icon, title row and whatever follows it. */
export function BannerHeader({ game, title, subtitle, badges, actions, size = "lg", children }: BannerHeaderProps) {
  const large = size === "lg";
  return (
    <header className="overflow-hidden rounded-2xl border bg-card">
      <GameBanner name={game.name} seed={game.seed} className={large ? "h-24 @xl:h-32" : "h-20 @xl:h-24"} />
      <div className={cn("flex flex-col gap-4 px-5 @xl:px-6", !children && "pb-5")}>
        <div className="flex flex-wrap items-start gap-x-4 gap-y-3">
          <GameIcon
            name={game.name}
            seed={game.seed}
            className={cn("rounded-2xl ring-4 ring-card", large ? "-mt-10 size-20 @xl:-mt-12 @xl:size-24" : "-mt-8 size-16")}
          />
          <div className="min-w-0 flex-1 space-y-1 pt-2">
            <div className="flex flex-wrap items-center gap-2">
              <h1 className="min-w-0 truncate text-2xl font-semibold tracking-tight" title={title}>
                {title}
              </h1>
              {badges}
            </div>
            {subtitle && <p className="truncate text-sm text-muted-foreground">{subtitle}</p>}
          </div>
          {actions && <div className="flex flex-wrap gap-2 @max-xl:w-full @xl:pt-4">{actions}</div>}
        </div>
        {children}
      </div>
    </header>
  );
}
