import type { ReactNode } from "react";
import Link from "volt-rs/link";

import { cn } from "@/lib/utils";

interface BentoTileProps {
  title?: string;
  /** A link at the top right of the tile, such as "All servers". */
  action?: { href: string; label: string };
  /** `hero` tints the tile with the brand colour; one per page. */
  tone?: "default" | "hero";
  className?: string;
  children: ReactNode;
}

/** One cell of the overview grid: a rounded panel with an optional title and link. */
export function BentoTile({ title, action, tone = "default", className, children }: BentoTileProps) {
  return (
    <section
      className={cn(
        "flex min-w-0 flex-col gap-4 rounded-2xl border p-5 sm:p-6",
        tone === "hero" ? "border-primary/40 bg-primary/15" : "bg-card",
        className,
      )}
    >
      {(title || action) && (
        <header className="flex items-baseline justify-between gap-3">
          {title && <h2 className="text-base font-semibold">{title}</h2>}
          {action && (
            <Link href={action.href} className="text-sm text-link underline-offset-4 hover:underline">
              {action.label}
            </Link>
          )}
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
