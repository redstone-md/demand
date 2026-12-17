import type { LucideIcon } from "lucide-react";

import { cn } from "@/lib/utils";

interface MetricTileProps {
  label: string;
  icon: LucideIcon;
  /** The figure in large type; a dash when unknown. */
  value?: string;
  /** A line under the figure, such as the total. */
  detail?: string;
  /** Fills a bar under the figure, 0–100; no bar when left out. */
  percent?: number;
  /** Whether a full bar is a warning (usage) or a low one is (remaining). */
  tone?: "usage" | "remaining";
}

/** One live figure of a machine: a large value, a muted line and an optional usage bar. */
export function MetricTile({ label, icon: Icon, value, detail, percent, tone = "usage" }: MetricTileProps) {
  const level = percent == null ? 0 : Math.min(100, Math.max(0, Math.round(percent)));
  const warn = tone === "usage" ? level >= 90 : level <= 10;
  return (
    <section className="flex min-w-0 flex-col gap-3 rounded-2xl border bg-card p-4 sm:p-5">
      <header className="flex items-center justify-between gap-3 text-sm text-muted-foreground">
        <h2>{label}</h2>
        <Icon className="size-4" aria-hidden="true" />
      </header>
      <div className="min-w-0">
        <p className="truncate text-2xl font-semibold tracking-tight tabular-nums sm:text-3xl">{value ?? "—"}</p>
        {detail && <p className="text-sm text-muted-foreground tabular-nums">{detail}</p>}
      </div>
      {percent !== undefined && (
        <div
          className="mt-auto h-1.5 overflow-hidden rounded-full bg-muted"
          role="meter"
          aria-label={label}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={level}
        >
          <div
            className={cn(
              "h-full rounded-full transition-[width] motion-reduce:transition-none",
              warn ? "bg-danger" : "bg-primary",
            )}
            style={{ width: `${level}%` }}
          />
        </div>
      )}
    </section>
  );
}
