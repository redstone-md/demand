import { saveWaitingRoom, type ServerView, type WaitingRoomPanel } from "@volt/api";
import { Palmtree } from "lucide-react";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";
import type { Field } from "@/components/forms/use-action-form";

/** What players see while the server starts: the island they stand on and the words they read. */
export function WaitingRoom({ server, panel }: { server: ServerView; panel: WaitingRoomPanel }) {
  const t = useTranslations("servers.waiting");
  const { room } = panel;
  const words: Field[] = [
    {
      name: "title",
      label: t("titleLabel"),
      hint: t("titleHint", { name: server.name }),
      required: false,
      defaultValue: room.title,
      placeholder: server.name,
    },
    {
      name: "hint",
      label: t("hintLabel"),
      hint: t("hintHint"),
      required: false,
      defaultValue: room.hint,
      placeholder: t("hintDefault"),
    },
  ];
  const island: Field = {
    name: "island",
    label: t("island"),
    wide: true,
    type: "cards",
    options: panel.islands.map((id) => ({ value: id, label: t(`islands.${id}`), image: `/islands/${id}.webp` })),
    defaultValue: room.island,
  };
  return (
    <ActionForm
      action={saveWaitingRoom}
      hidden={{ id: server.id }}
      submit={t("save")}
      card
      groups={[
        {
          id: "waiting",
          title: t("title"),
          description: t(panel.onIsland ? "text" : "textMods"),
          icon: Palmtree,
          columns: 2,
          fields: panel.onIsland ? [island, ...words] : words,
        },
      ]}
    >
      {panel.outdated && <p className="rounded-xl border bg-muted/40 px-4 py-3 text-sm">{t("outdated")}</p>}
    </ActionForm>
  );
}
