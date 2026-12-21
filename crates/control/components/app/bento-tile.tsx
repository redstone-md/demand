import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import Link from "volt-rs/link";

import { cn } from "@/lib/utils";

interface BentoTileProps {
  title?: string;
  /** A small icon before the title. */
  icon?: LucideIcon;
  /** A link at the top right of the tile, such as "All servers". */
  action?: { href: string; label: string };
  /** `hero` tints the tile with the brand colour; one per page. */
  tone?: "default" | "hero";
  /** Controls at the right of the title, such as a period switch. */
  controls?: ReactNode;
  className?: string;
  children: ReactNode;
}

/** One cell of a page grid: a rounded panel with an optional title and link. Its content sizes itself by the tile. */
export function BentoTile({ title, icon: Icon, action, controls, tone = "default", className, children }: BentoTileProps) {
  return (
    <section
      data-reveal
      className={cn(
        "@container flex min-w-0 flex-col gap-4 rounded-2xl border p-5 @xl:p-6",
        tone === "hero" ? "border-primary/40 bg-primary/15" : "bg-card",
        className,
      )}
    >
      {(title || action || controls) && (
        <header className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
          {title && (
            <h2 className="flex min-w-0 items-center gap-2 text-base font-semibold">
              {Icon && <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />}
              {title}
            </h2>
          )}
          {action && (
            <Link href={action.href} className="shrink-0 text-sm text-link underline-offset-4 hover:underline">
              {action.label}
            </Link>
          )}
          {controls}
        </header>
      )}
      {children}
    </section>
  );
}

/** The quiet text a tile shows before its domain has data. */
export function TileEmpty({ children }: { children: ReactNode }) {
  return <p className="text-sm leading-relaxed text-muted-foreground">{children}</p>;
}
