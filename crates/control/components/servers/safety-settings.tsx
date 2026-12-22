import { saveCopies, type SafetyPanel, type ServerView } from "@volt/api";
import { CopyCheck } from "lucide-react";
import { useFormatter, useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";
import { useNow } from "@/components/servers/console/use-now";
import { formatBytes } from "@/components/machines/format";

const MINUTES = [5, 15, 30, 60];

/** How often a spare copy is made, and whether the server may go on from it without asking. */
export function SafetySettings({ server, panel }: { server: ServerView; panel: SafetyPanel }) {
  const t = useTranslations("servers.safety");
  const format = useFormatter();
  const now = useNow(30_000);
  const { copy } = panel;
  const state = () => {
    if (copy) {
      const ago = now === null ? "" : format.relativeTime(new Date(copy.at), new Date(now));
      return t("latest", { ago, machine: copy.machine, size: formatBytes(copy.bytes) });
    }
    return t(panel.possible ? "none" : "alone");
  };
  return (
    <ActionForm
      action={saveCopies}
      hidden={{ id: server.id }}
      submit={t("save")}
      only="safety"
      groups={[
        {
          id: "safety",
          title: t("title"),
          description: t("text"),
          icon: CopyCheck,
          fields: [
            {
              name: "copyMinutes",
              label: t("every"),
              hint: t("everyHint"),
              options: [...MINUTES.map((minutes) => ({ value: String(minutes), label: t("minutes", { minutes }) })), { value: "0", label: t("never") }],
              defaultValue: String(panel.copyMinutes),
            },
            {
              name: "alone",
              label: t("when"),
              hint: t("whenHint"),
              required: false,
              options: [
                { value: "", label: t("ask") },
                { value: "on", label: t("auto") },
              ],
              defaultValue: panel.resumeAlone ? "on" : "",
            },
          ],
        },
      ]}
    >
      <p className="rounded-xl border bg-muted/40 px-4 py-3 text-sm">{state()}</p>
    </ActionForm>
  );
}
