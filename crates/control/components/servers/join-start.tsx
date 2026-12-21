import { setJoinStart, type BridgePanel, type ServerView } from "@volt/api";
import { DoorOpen, TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { ActionForm, type FieldGroup } from "@/components/forms/action-form";
import { Button } from "@/components/ui/button";

type Translate = ReturnType<typeof useTranslations<"servers.join">>;
type Field = FieldGroup["fields"][number];

/** Minecraft's own port, the one players do not have to type. */
const USUAL_PORT = 25565;

function hint(t: Translate, server: ServerView, panel: BridgePanel): string {
  switch (panel.joinStart) {
    case "on":
      return t("onHint", { port: String(panel.bridge?.port ?? "") });
    case "off": {
      const text = t("offHint", { port: String(panel.joinPort ?? "") });
      return server.port === USUAL_PORT ? `${text} ${t("defaultHint", { wanted: String(USUAL_PORT) })}` : text;
    }
    case "bridged":
      return t("bridgedHint");
    case "machine_offline":
      return t("offlineHint");
    default:
      return t("needsHint");
  }
}

/** The box in the Sleep section; it can be changed only where the server's own machine can wait for players. */
export function joinField(t: Translate, server?: ServerView, panel?: BridgePanel): Field {
  const field = { name: "wakeOnJoin", label: t("label"), type: "checkbox" as const, required: false };
  if (!server || !panel) return { ...field, hint: t("newHint"), defaultValue: "on" };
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

/** Whether a join starts the server, on its overview, with the switch where it is off. */
export function JoinStartRow({ server, panel }: { server: ServerView; panel: BridgePanel }) {
  const t = useTranslations("servers.join");
  const state = panel.joinStart;
  if (state === "unsupported") return null;
  if (state === "on" || state === "bridged") {
    return (
      <p className="flex items-start gap-2 text-sm">
        <DoorOpen className="mt-0.5 size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
        {t("on")}
      </p>
    );
  }
  const may = server.capabilities.includes("server.settings");
  return (
    <div className="grid gap-3 rounded-lg border px-3 py-2.5">
      <p className="flex items-start gap-2 text-sm">
        <TriangleAlert className="mt-0.5 size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
        <span className="min-w-0">
          {t(server.idleAfter > 0 ? "asleep" : "off")}
          {may && <span className="mt-1 block text-xs leading-relaxed text-muted-foreground">{hint(t, server, panel)}</span>}
        </span>
      </p>
      {may && state === "off" && (
        <ActionForm action={setJoinStart} hidden={{ id: server.id, on: "on" }} submit={t("turnOn")} variant="outline" />
      )}
      {may && state === "needs_bridge" && (
        <Button asChild variant="outline" className="justify-self-start">
          <Link href={`/servers/${server.id}/settings`}>{t("openSettings")}</Link>
        </Button>
      )}
    </div>
  );
}
