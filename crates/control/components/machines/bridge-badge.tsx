import type { BridgeTraffic } from "@volt/api";
import { Waypoints } from "lucide-react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { Badge } from "@/components/ui/badge";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";

interface BridgeBadgeProps {
  count: number;
  /** What the links to game machines carry, from the last heartbeat; absent while offline. */
  traffic?: BridgeTraffic | null;
}

/** Shown on a machine that relays players to servers; its tooltip tells what the links carry. Nothing for a machine without bridges. */
export function BridgeBadge({ count, traffic }: BridgeBadgeProps) {
  const t = useTranslations("machines");
  if (count === 0) return null;
  const summary = traffic
    ? t("bridgeTraffic", {
        links: traffic.links,
        streams: traffic.streams,
        sent: formatBytes(traffic.bytesSent),
        received: formatBytes(traffic.bytesReceived),
      })
    : t("bridgeTrafficUnknown");
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        {/* Focusable, so keyboard users reach the tooltip; screen readers get the summary in the badge. */}
        <Badge variant="outline" className="gap-1" tabIndex={0}>
          <Waypoints aria-hidden="true" />
          {t("bridgeFor", { count })}
          <span className="sr-only">. {summary}</span>
        </Badge>
      </TooltipTrigger>
      <TooltipContent>{summary}</TooltipContent>
    </Tooltip>
  );
}
