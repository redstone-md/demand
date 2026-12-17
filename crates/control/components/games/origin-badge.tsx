import type { EggOrigin } from "@volt/api";
import { useTranslations } from "use-intl";

import { Badge } from "@/components/ui/badge";

/** Where an egg came from; imported eggs, the usual case, show nothing. */
export function OriginBadge({ origin }: { origin: EggOrigin }) {
  const t = useTranslations("games.origin");
  if (origin === "imported") return null;
  return <Badge variant={origin === "builtin" ? "secondary" : "outline"}>{t(origin)}</Badge>;
}
