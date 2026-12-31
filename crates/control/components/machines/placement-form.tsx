import { setMachinePlacement, type MachineView } from "@volt/api";
import { Shuffle } from "lucide-react";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";

/** Whether automatic placement may put servers on this machine of the owner's. On by default. */
export function PlacementForm({ machine }: { machine: MachineView }) {
  const t = useTranslations("machines.placement");
  return (
    <ActionForm
      action={setMachinePlacement}
      hidden={{ id: machine.id }}
      submit={t("save")}
      card
      groups={[
        {
          id: "placement",
          title: t("title"),
          description: t("text"),
          icon: Shuffle,
          fields: [
            {
              name: "on",
              label: t("label"),
              required: false,
              options: [
                { value: "", label: t("off") },
                { value: "on", label: t("on") },
              ],
              defaultValue: machine.autoPlacement ? "on" : "",
            },
          ],
        },
      ]}
    />
  );
}
