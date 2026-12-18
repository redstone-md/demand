import { Moon } from "lucide-react";
import { useTranslations } from "use-intl";

import { useNow } from "@/components/servers/console/use-now";
import { cn } from "@/lib/utils";

const MINUTE_MS = 60_000;

/** Whole minutes left until `sleepsAt`, rounded up, so the last minute reads 1 until it has passed. */
function minutesLeft(sleepsAt: number, now: number): number {
  return Math.ceil((sleepsAt - now) / MINUTE_MS);
}

/** "Sleeps in 7 min" while an online server is empty; renders after mount, since it reads the clock. */
export function SleepCountdown({ sleepsAt, className }: { sleepsAt: number | null | undefined; className?: string }) {
  const t = useTranslations("servers.idle");
  const now = useNow(15_000);
  if (!sleepsAt || now === null) return null;
  const minutes = minutesLeft(sleepsAt, now);
  return (
    <p className={cn("flex items-center gap-1.5 text-xs text-muted-foreground tabular-nums", className)}>
      <Moon className="size-3.5" aria-hidden="true" />
      {minutes > 0 ? t("sleepsIn", { minutes }) : t("sleepsNow")}
    </p>
  );
}
