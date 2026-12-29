import type { ReactNode } from "react";

import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

export type Tone = "good" | "warn" | "bad" | "muted";

const TONES: Record<Tone, string> = {
  good: "border-primary/30 bg-primary/10 text-link",
  warn: "border-chart-4/30 bg-chart-4/10 text-chart-4",
  bad: "border-danger/30 bg-danger/10 text-danger",
  muted: "border-border bg-muted/40 text-muted-foreground",
};

/** A small status badge in the theme's success, warning, error or neutral colours. */
export function ToneBadge({ tone, className, children }: { tone: Tone; className?: string; children: ReactNode }) {
  return (
    <Badge variant="outline" className={cn(TONES[tone], className)}>
      {children}
    </Badge>
  );
}
