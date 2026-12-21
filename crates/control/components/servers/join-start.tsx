import { setJoinStart, type BridgePanel, type ServerView } from "@volt/api";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import type { Field } from "@/components/forms/use-action-form";
import { isTransitional, runLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";

type Translate = ReturnType<typeof useTranslations<"servers">>;

/** Minecraft's own port, the one players do not have to type. */
const USUAL_PORT = 25565;

function hint(t: Translate, server: ServerView, panel: BridgePanel): string {
  switch (panel.joinStart) {
    case "on":
      return t("join.onHint", { port: String(panel.bridge?.port ?? "") });
    case "off": {
      const text = t("join.offHint", { port: String(panel.joinPort ?? "") });
      return server.port === USUAL_PORT ? `${text} ${t("join.defaultHint", { wanted: String(USUAL_PORT) })}` : text;
    }
    case "bridged":
      return t("join.bridgedHint");
    case "machine_offline":
      return t("join.offlineHint");
    default:
      return t("join.needsHint");
  }
}

/** The box in the Sleep section; it can be changed only where the server's own machine can wait for players. */
export function joinField(t: Translate, server?: ServerView, panel?: BridgePanel): Field {
  const field = { name: "wakeOnJoin", label: t("join.label"), type: "checkbox" as const, required: false };
  if (!server || !panel) return { ...field, hint: t("join.newHint"), defaultValue: "on" };
  const state = panel.joinStart;
  return {
    ...field,
    hint: hint(t, server, panel),
    defaultValue: state === "on" || state === "bridged" ? "on" : "",
    disabled: !changeable(panel),
  };
}

const changeable = (panel: BridgePanel) => panel.joinStart === "on" || panel.joinStart === "off";

/** What the form showed, so that saving it changes the switch only when the owner did. */
export function joinShown(panel: BridgePanel): string | undefined {
  return changeable(panel) ? panel.joinStart : undefined;
}

/** What the overview says while a server sleeps and no join wakes it, with the way to change that; `null` otherwise. */
export function useJoinNotice(server: ServerView, panel: BridgePanel): { text: string; action: ReactNode } | null {
  const t = useTranslations("servers");
  const { joinStart } = panel;
  const label = runLabel(server);
  const down = label !== "online" && !isTransitional(label);
  // A running cloud server needs a second machine for this, which can wait until it sleeps.
  const silent = joinStart !== "off" && !(joinStart === "needs_bridge" && down);
  if (silent || !server.idleAfter || !server.capabilities.includes("server.settings")) return null;
  if (joinStart === "needs_bridge") {
    const action = (
      <Button asChild size="sm" variant="outline">
        <Link href={`/servers/${server.id}/settings#bridge`}>{t("join.openSettings")}</Link>
      </Button>
    );
    return { text: t("join.asleep"), action };
  }
  const action = (
    <Form action={setJoinStart}>
      <input type="hidden" name="id" value={server.id} />
      <input type="hidden" name="on" value="on" />
      <Button type="submit" size="sm">
        {t("join.turnOn")}
      </Button>
    </Form>
  );
  return { text: t("join.asleepPort", { port: String(panel.joinPort ?? "") }), action };
}
