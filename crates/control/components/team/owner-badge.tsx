import { useTranslations } from "use-intl";

import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

/** Marks a resource of another account the viewer reaches through a grant; nothing for the viewer's own. */
export function OwnerBadge({ owner, className }: { owner?: string | null; className?: string }) {
  const t = useTranslations("team");
  if (!owner) return null;
  return (
    <Badge variant="outline" className={cn("min-w-0", className)}>
      <span className="truncate">{t("sharedBy", { owner })}</span>
    </Badge>
  );
}
