import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";

/** Tones shared by the rail's meters and values. */
export type Tone = "good" | "info" | "warn" | "bad" | "muted";

export const TONE_TEXT: Record<Tone, string> = {
  good: "text-link",
  info: "text-info",
  warn: "text-warning",
  bad: "text-danger",
  muted: "text-muted-foreground",
};

interface RailFactProps {
  icon: LucideIcon;
  label: string;
  children: ReactNode;
}

/** One fact beside the console: a labelled row in the rail, a small chip in the strip above it on narrow pages. */
export function RailFact({ icon: Icon, label, children }: RailFactProps) {
  return (
    <div className="flex min-w-0 shrink-0 items-center gap-2 text-sm @max-4xl:rounded-full @max-4xl:border @max-4xl:bg-card @max-4xl:px-3 @max-4xl:py-1 @max-4xl:text-xs @4xl:min-h-8 @4xl:justify-between @4xl:gap-3">
      <dt className="flex shrink-0 items-center gap-2 text-muted-foreground">
        <Icon className="size-3.5" aria-hidden="true" />
        <span className="@max-4xl:sr-only">{label}</span>
      </dt>
      <dd className="flex min-w-0 items-center gap-1.5 text-right font-medium">{children}</dd>
    </div>
  );
}
