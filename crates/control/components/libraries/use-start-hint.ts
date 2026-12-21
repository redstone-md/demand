import type { Holder, StartPreview, SwapView } from "@volt/api";
import { useTranslations } from "use-intl";

import { useServerText } from "@/lib/i18n/server-text";

export interface StartHint {
  text: string;
  tone: "muted" | "busy" | "danger";
  /** Start would be refused now. */
  blocked: boolean;
}

/** What pressing Start does now, or how the swap for the server goes; nothing when it simply starts. */
export function useStartHint() {
  const t = useTranslations("libraries");
  const serverText = useServerText();
  const names = (holders: Holder[]) => holders.map((holder) => holder.name ?? t("another")).join(", ");
  const counted = (holders: Holder[]) =>
    holders
      .map((holder) => {
        const name = holder.name ?? t("another");
        return holder.players == null ? t("playersUnknown", { name }) : t("playing", { name, count: holder.players });
      })
      .join(", ");
  return (server: string, start: StartPreview, swap: SwapView | null | undefined, up: boolean): StartHint | null => {
    if (swap && swap.stage !== "failed") {
      const servers = swap.stopping.join(", ") || t("another");
      const text = swap.stage === "stopping" ? t("stopping", { servers, server }) : t("starting", { server });
      return { text, tone: "busy", blocked: false };
    }
    if (up) return null;
    if (swap) return { text: t("failed", { error: serverText(swap.error ?? "") }), tone: "danger", blocked: false };
    if (start.kind === "swap") {
      // Idle servers come with a count of zero; one without a count is already on its way down.
      const waits = start.stops.every((holder) => holder.players == null);
      return { text: t(waits ? "willWait" : "willStop", { servers: names(start.stops) }), tone: "muted", blocked: false };
    }
    if (start.kind === "refused") {
      const servers = start.reason === "denied" ? names(start.holders) : counted(start.holders);
      return { text: t(start.reason, { servers }), tone: "muted", blocked: true };
    }
    return null;
  };
}
