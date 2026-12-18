import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

/** Tones shared by the rail's meters and values. */
export type Tone = "good" | "info" | "warn" | "bad" | "muted";

export const TONE_TEXT: Record<Tone, string> = {
  good: "text-link",
  info: "text-info",
  warn: "text-warning",
  bad: "text-danger",
  muted: "text-muted-foreground",
};

const TONE_FILL: Record<Tone, string> = {
  good: "bg-link",
  info: "bg-info",
  warn: "bg-warning",
  bad: "bg-danger",
  muted: "bg-muted-foreground",
};

interface RailCardProps {
  icon: LucideIcon;
  label: string;
  children: ReactNode;
  /** A control at the right of the label, such as a copy button. */
  action?: ReactNode;
  className?: string;
}

/** One fact in the console's side rail: an icon, a label and the value below. */
export function RailCard({ icon: Icon, label, children, action, className }: RailCardProps) {
  return (
    <section className={cn("flex min-w-0 flex-col gap-1.5 rounded-2xl border bg-card px-4 py-3", className)}>
      <header className="flex min-h-6 items-center justify-between gap-2">
        <h3 className="flex items-center gap-2 text-xs font-medium text-muted-foreground">
          <Icon className="size-3.5" aria-hidden="true" />
          {label}
        </h3>
        {action}
      </header>
      <div className="min-w-0 text-sm font-medium">{children}</div>
    </section>
  );
}

/** A thin bar for a share from 0 to 1. */
export function Meter({ value, tone, label }: { value: number; tone: Tone; label: string }) {
  const percent = Math.round(Math.min(1, Math.max(0, value)) * 100);
  return (
    <div
      role="meter"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={percent}
      className="mt-1 h-1 overflow-hidden rounded-full bg-muted"
    >
      <div
        className={cn("h-full rounded-full transition-[width] duration-300 motion-reduce:transition-none", TONE_FILL[tone])}
        style={{ width: `${percent}%` }}
      />
    </div>
  );
}
