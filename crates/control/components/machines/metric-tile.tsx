import type { LucideIcon } from "lucide-react";

import { UsageBar } from "@/components/app/usage-bar";
import { Ticker } from "@/components/motion/ticker";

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
  return (
    <section data-reveal className="flex min-w-0 flex-col gap-3 rounded-2xl border bg-card p-4 @xl:p-5">
      <header className="flex items-center justify-between gap-3 text-sm text-muted-foreground">
        <h2>{label}</h2>
        <Icon className="size-4" aria-hidden="true" />
      </header>
      <div className="min-w-0">
        <p className="truncate text-2xl font-semibold tracking-tight tabular-nums @xl:text-3xl">{value === undefined ? "—" : <Ticker value={value} />}</p>
        {detail && <p className="text-sm text-muted-foreground tabular-nums">{detail}</p>}
      </div>
      {percent !== undefined && <UsageBar label={label} percent={percent} tone={tone} className="mt-auto" />}
    </section>
  );
}
