import type { ServerView } from "@volt/api";
import { useTranslations } from "use-intl";

import { LiveDot } from "@/components/motion/live-dot";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

/** What the badge says: the phase the machine reports, or why there is none. */
export type RunLabel = NonNullable<ServerView["run"]>["phase"] | "noMachine" | "machineOffline";

/** The phase of a server, or why it has none: not placed on a machine, or its machine is offline. An
 * automatic server has a phase before its machine exists. */
export function runLabel(server: Pick<ServerView, "machineId" | "run">): RunLabel {
  if (server.run) return server.run.phase;
  return server.machineId ? "machineOffline" : "noMachine";
}

/** Phases that end on their own; pages refresh quickly while a server is in one. */
export const isTransitional = (label: RunLabel) =>
  label === "waking" || label === "installing" || label === "starting" || label === "stopping";

const DOT: Record<RunLabel, string> = {
  noMachine: "bg-muted-foreground/50",
  machineOffline: "bg-muted-foreground/50",
  offline: "bg-muted-foreground/50",
  waking: "bg-primary/60",
  installing: "bg-primary/60",
  starting: "bg-primary/60",
  stopping: "bg-primary/60",
  online: "bg-primary",
  failed: "bg-danger",
};

/** The run state of a server as a badge with a dot that pulses while it is busy or online. */
export function RunBadge({ server }: { server: Pick<ServerView, "machineId" | "run"> }) {
  const t = useTranslations("servers.run");
  const label = runLabel(server);
  const pulse = label === "online" || isTransitional(label);
  return (
    <Badge variant="secondary" className="gap-1.5">
      <LiveDot pulse={pulse} className={DOT[label]} />
      {t(label)}
    </Badge>
  );
}
