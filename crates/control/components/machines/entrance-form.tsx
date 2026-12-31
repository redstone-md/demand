import { setMachineEntrance, type EntranceView, type MachineView } from "@volt/api";
import { DoorOpen } from "lucide-react";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";

/** Whether the owner's servers get their public address on this machine. */
export function EntranceForm({ machine, entrance }: { machine: MachineView; entrance: EntranceView }) {
  const t = useTranslations("machines.entrance");
  return (
    <ActionForm
      action={setMachineEntrance}
      hidden={{ id: machine.id }}
      submit={t("save")}
      card
      groups={[
        {
          id: "entrance",
          title: t("title"),
          description: t("text"),
          icon: DoorOpen,
          fields: [
            {
              name: "on",
              label: t("label"),
              required: false,
              options: [
                { value: "", label: t("off") },
                { value: "on", label: t(entrance.automatic ? "onAutomatic" : "on") },
              ],
              defaultValue: entrance.open ? "on" : "",
            },
            {
              name: "publicHost",
              label: t("host"),
              hint: entrance.host && !entrance.publicHost ? t("hostNow", { host: entrance.host }) : t("hostHint"),
              required: false,
              defaultValue: entrance.publicHost ?? "",
            },
          ],
        },
      ]}
    >
      <p className="text-sm text-muted-foreground">
        {t("ports", { first: String(entrance.firstPort), tunnel: String(entrance.tunnelPort) })}
        {entrance.servers > 0 && ` ${t("servers", { count: entrance.servers })}`}
      </p>
    </ActionForm>
  );
}
