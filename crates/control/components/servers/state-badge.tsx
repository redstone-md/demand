import type { ServerState } from "@volt/api";
import { useTranslations } from "use-intl";

import { Badge } from "@/components/ui/badge";

/** The lifecycle state of a server, as a quiet badge. */
export function StateBadge({ state }: { state: ServerState }) {
  const t = useTranslations("servers.state");
  return <Badge variant="secondary">{t(state)}</Badge>;
}
