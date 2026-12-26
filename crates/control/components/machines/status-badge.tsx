import { useTranslations } from "use-intl";

import { LiveDot } from "@/components/motion/live-dot";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

/** Online or offline, with a dot that pulses while connected. */
export function MachineStatus({ online }: { online: boolean }) {
  const t = useTranslations("machines");
  return (
    <Badge variant="secondary" className="gap-1.5">
      <LiveDot pulse={online} className={online ? "bg-primary" : "bg-muted-foreground/50"} />
      {online ? t("online") : t("offline")}
    </Badge>
  );
}
