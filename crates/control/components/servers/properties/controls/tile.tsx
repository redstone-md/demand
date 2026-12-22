import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

interface TileProps {
  title?: string;
  /** Names a group without a visible title. */
  label?: string;
  text?: string;
  /** At the right of the title. */
  aside?: ReactNode;
  className?: string;
  children: ReactNode;
}

/** A group of settings; it sizes its content by its own width. */
export function Tile({ title, label, text, aside, className, children }: TileProps) {
  return (
    <section aria-label={label ?? title} className={cn("@container flex min-w-0 flex-col gap-3 rounded-2xl border bg-card p-4", className)}>
      {title && (
        <header className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2">
          <div className="min-w-0 space-y-0.5">
            <h2 className="text-base font-semibold">{title}</h2>
            {text && <p className="text-xs leading-relaxed text-muted-foreground">{text}</p>}
          </div>
          {aside}
        </header>
      )}
      {children}
    </section>
  );
}
