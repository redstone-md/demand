import { useTranslations } from "use-intl";

import { Badge } from "@/components/ui/badge";

/** Marks a resource of another account the viewer reaches through a grant; nothing for the viewer's own. */
export function OwnerBadge({ owner }: { owner?: string | null }) {
  const t = useTranslations("team");
  if (!owner) return null;
  return (
    <Badge variant="outline" className="min-w-0">
      <span className="truncate">{t("sharedBy", { owner })}</span>
    </Badge>
  );
}
