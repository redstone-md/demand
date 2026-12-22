import type { Holder, StartHint } from "@volt/api";
import { useTranslations } from "use-intl";

import { useServerText } from "@/lib/i18n/server-text";

export interface HintLine {
  text: string;
  tone: "muted" | "busy" | "danger";
}

/** What pressing Start does to others, how the room for a server is being made, or whom it fell asleep for; nothing
 * when it simply starts. */
export function useStartHint() {
  const t = useTranslations("room");
  const serverText = useServerText();
  const names = (holders: Holder[]) => holders.map((holder) => holder.name ?? t("another")).join(", ");
  const counted = (holders: Holder[]) =>
    holders
      .map((holder) => {
        const name = holder.name ?? t("another");
        return holder.players == null ? t("playersUnknown", { name }) : t("playing", { name, count: holder.players });
      })
      .join(", ");
  const start = (hint: StartHint): string | null => {
    if (hint.start.kind === "swap") {
      const { stops } = hint.start;
      // Empty servers come with a count of zero; one without a count is already on its way down.
      const waits = stops.every((holder) => holder.players == null);
      return t(waits ? "willWait" : "willStop", { servers: names(stops), count: stops.length });
    }
    if (hint.start.kind === "refused") {
      const { reason, holders } = hint.start;
      return t(reason, { servers: reason === "denied" ? names(holders) : counted(holders) });
    }
    return null;
  };
  return (server: string, hint: StartHint, up: boolean): HintLine | null => {
    const { swap } = hint;
    if (swap && swap.stage !== "failed") {
      const servers = swap.stopping.join(", ") || t("another");
      const count = Math.max(1, swap.stopping.length);
      return { text: swap.stage === "stopping" ? t("stopping", { servers, server, count }) : t("starting", { server }), tone: "busy" };
    }
    if (up) return null;
    if (swap) return { text: t("failed", { error: serverText(swap.error ?? "") }), tone: "danger" };
    const slept = hint.sleptFor ? t("sleptFor", { server: hint.sleptFor.name ?? t("another") }) : null;
    const text = [slept, start(hint)].filter(Boolean).join(" ");
    return text ? { text, tone: "muted" } : null;
  };
}
