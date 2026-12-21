import { cn } from "@/lib/utils";

interface UsageBarProps {
  /** What the bar measures, for screen readers. */
  label: string;
  /** 0–100; values outside are clamped. */
  percent: number;
  /** Whether a full bar is a warning (usage) or a low one is (remaining). */
  tone?: "usage" | "remaining";
  className?: string;
}

/** A thin meter that turns red when little is left. */
export function UsageBar({ label, percent, tone = "usage", className }: UsageBarProps) {
  const level = Math.min(100, Math.max(0, Math.round(percent)));
  const warn = tone === "usage" ? level >= 90 : level <= 10;
  return (
    <div
      className={cn("h-1.5 overflow-hidden rounded-full bg-muted", className)}
      role="meter"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={level}
    >
      <div
        className={cn("h-full rounded-full transition-[width] motion-reduce:transition-none", warn ? "bg-danger" : "bg-primary")}
        style={{ width: `${level}%` }}
      />
    </div>
  );
}
