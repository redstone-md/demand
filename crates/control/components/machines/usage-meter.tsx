import { formatBytes } from "@/components/machines/format";

interface UsageMeterProps {
  label: string;
  total: number;
  /** `undefined` until the first heartbeat. */
  available?: number | null;
  /** Shown when nothing was reported. */
  empty: string;
  usedLabel: (used: string, total: string) => string;
}

/** A labelled bar of how much of a resource is used. */
export function UsageMeter({ label, total, available, empty, usedLabel }: UsageMeterProps) {
  const known = available != null && total > 0;
  const used = known ? Math.max(0, total - available) : 0;
  const percent = known ? Math.round((used / total) * 100) : 0;
  return (
    <div className="grid gap-1.5">
      <div className="flex items-baseline justify-between gap-3 text-sm">
        <span className="text-muted-foreground">{label}</span>
        <span className="font-medium tabular-nums">{known ? usedLabel(formatBytes(used), formatBytes(total)) : empty}</span>
      </div>
      <div
        className="h-1.5 overflow-hidden rounded-full bg-muted"
        role="meter"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={percent}
      >
        <div className="h-full rounded-full bg-primary transition-[width] motion-reduce:transition-none" style={{ width: `${percent}%` }} />
      </div>
    </div>
  );
}
