import { setJoinCloud, type ServerDetailPage } from "@volt/api";
import { CloudCog } from "lucide-react";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";

/** Whether a join can matter to the clouds: it starts the server, and the server may be put on a cloud machine. */
export function joinCloudShown({ server, bridge, cloud }: ServerDetailPage): boolean {
  const on = Boolean(bridge.bridge?.createMachine);
  const wakes = Boolean(bridge.bridge) && (bridge.joinStart === "on" || bridge.joinStart === "bridged");
  // Without the right to spend, all one can do is turn it off.
  const offered = server.autoPlaced && Boolean(cloud?.quotes.length) && server.capabilities.includes("clouds.manage");
  return wakes && (on || offered);
}

/** Lets a join create a cloud machine for a server that has none, which costs money. */
export function JoinCloud({ data }: { data: ServerDetailPage }) {
  const t = useTranslations("servers.joinCloud");
  const { server, bridge } = data;
  const on = Boolean(bridge.bridge?.createMachine);
  const { wakeList } = bridge;
  const warning = !wakeList ? "anyoneAlways" : wakeList.outdated ? "outdated" : wakeList.wakers === "anyone" ? "anyone" : null;
  return (
    <ActionForm
      action={setJoinCloud}
      hidden={{ id: server.id }}
      submit={t("save")}
      card
      note={warning ? t(warning) : undefined}
      groups={[
        {
          id: "joinCloud",
          title: t("title"),
          description: t("text"),
          icon: CloudCog,
          fields: [
            {
              name: "on",
              label: t("label"),
              type: "cards",
              required: false,
              options: [
                { value: "", label: t("off"), hint: t("offHint") },
                { value: "on", label: t("on"), hint: t("onHint") },
              ],
              defaultValue: on ? "on" : "",
            },
          ],
        },
      ]}
    />
  );
}
