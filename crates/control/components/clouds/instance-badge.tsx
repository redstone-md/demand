import type { InstanceState } from "@volt/api";
import { useTranslations } from "use-intl";

import { LiveDot } from "@/components/motion/live-dot";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

const DOT: Record<InstanceState, string> = {
  pending: "bg-primary/60",
  running: "bg-primary",
  stopping: "bg-primary/60",
  stopped: "bg-muted-foreground/50",
  gone: "bg-danger",
  unknown: "bg-muted-foreground/50",
};

/** States that end on their own; the cloud pages refresh quickly while a machine is in one. */
export const isChanging = (state: InstanceState) => state === "pending" || state === "stopping";

/** The state of a cloud instance, as its cloud reports it. */
export function InstanceBadge({ state }: { state: InstanceState }) {
  const t = useTranslations("clouds.state");
  const pulse = state === "running" || isChanging(state);
  return (
    <Badge variant="secondary" className="gap-1.5">
      <LiveDot pulse={pulse} className={DOT[state]} />
      {t(state)}
    </Badge>
  );
}
