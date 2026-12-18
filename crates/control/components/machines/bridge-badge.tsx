import { Waypoints } from "lucide-react";
import { useTranslations } from "use-intl";

import { Badge } from "@/components/ui/badge";

/** Shown on a machine that relays players to servers elsewhere; nothing for a machine without bridges. */
export function BridgeBadge({ count }: { count: number }) {
  const t = useTranslations("machines");
  if (count === 0) return null;
  return (
    <Badge variant="outline" className="gap-1">
      <Waypoints aria-hidden="true" />
      {t("bridgeFor", { count })}
    </Badge>
  );
}
