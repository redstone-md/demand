import { useTranslations } from "use-intl";

import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

/** Online or offline, with a dot that pulses while connected. */
export function MachineStatus({ online }: { online: boolean }) {
  const t = useTranslations("machines");
  return (
    <Badge variant="secondary" className="gap-1.5">
      <span className="relative flex size-2" aria-hidden="true">
        {online && <span className="absolute inline-flex size-full animate-ping rounded-full bg-primary/60 motion-reduce:animate-none" />}
        <span className={cn("relative inline-flex size-2 rounded-full", online ? "bg-primary" : "bg-muted-foreground/50")} />
      </span>
      {online ? t("online") : t("offline")}
    </Badge>
  );
}
