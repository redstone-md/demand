import type { RightsView } from "@volt/api";
import { useTranslations } from "use-intl";

import { Badge } from "@/components/ui/badge";

import { CAPABILITIES } from "./rights";

/** A grant in one line: its preset, the permissions of a custom one, and how many servers it reaches. */
export function RightsSummary({ rights }: { rights: RightsView }) {
  const t = useTranslations("team");
  const custom = rights.preset === "custom";
  const permissions = CAPABILITIES.filter(({ id }) => rights.capabilities.includes(id)).map(({ key }) =>
    t(`capabilities.${key}`),
  );
  return (
    <div className="flex min-w-0 flex-wrap items-center gap-2 text-xs text-muted-foreground">
      <Badge variant="secondary">{t(`presets.${rights.preset}.name`)}</Badge>
      <span>{rights.allServers ? t("scope.allShort") : t("scope.count", { count: rights.servers.length })}</span>
      {custom && permissions.length > 0 && <span className="truncate">{permissions.join(", ")}</span>}
    </div>
  );
}
