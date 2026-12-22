import { createLimit, updateLimit, type LimitOptions, type LimitView } from "@volt/api";
import { Boxes, Gauge, ShieldCheck } from "lucide-react";
import { useTranslations } from "use-intl";

import { TileEmpty } from "@/components/app/bento-tile";
import { ActionForm, type FieldGroup } from "@/components/forms/action-form";
import { StepForm } from "@/components/forms/step-form";

const FIELD = "server.";

type Translate = ReturnType<typeof useTranslations<"room.form">>;

/** The sections both forms share: `limit` fills them in, and is left out for a new one. */
export function limitGroups(t: Translate, options: LimitOptions, limit?: LimitView): FieldGroup[] {
  const inside = new Set(limit?.servers.map((server) => FIELD + server.id));
  const groups: FieldGroup[] = [
    {
      id: "general",
      title: t("general"),
      description: t("generalText"),
      icon: Gauge,
      columns: 2,
      fields: [
        { name: "name", label: t("name"), defaultValue: limit?.name },
        {
          name: "maxRunning",
          label: t("maxRunning"),
          hint: t("maxRunningHint", { max: options.maxRunning }),
          type: "number",
          min: 1,
          max: options.maxRunning,
          defaultValue: String(limit?.maxRunning ?? 1),
        },
      ],
    },
    {
      id: "servers",
      title: t("servers"),
      description: t("serversText"),
      icon: Boxes,
      columns: 2,
      fields: options.servers.map((server) => ({
        name: server.field,
        label: server.name,
        type: "checkbox" as const,
        hint: server.limit ? t("taken", { limit: server.limit }) : server.game,
        required: false,
        disabled: Boolean(server.limit),
        defaultValue: inside.has(server.field) ? "on" : undefined,
      })),
    },
    {
      id: "access",
      title: t("access"),
      description: t("accessText"),
      icon: ShieldCheck,
      fields: [
        {
          name: "openSwap",
          label: t("openSwap"),
          hint: t("openSwapHint"),
          type: "checkbox",
          required: false,
          defaultValue: limit?.openSwap ? "on" : undefined,
        },
      ],
    },
  ];
  return groups.filter((group) => group.fields.length > 0);
}

/** A new limit of account `owner`, step by step. */
export function NewLimitForm({ options, owner }: { options: LimitOptions; owner: string }) {
  const t = useTranslations("room.form");
  const groups = limitGroups(t, options);
  return (
    <StepForm
      action={createLimit}
      steps={groups.map(({ id, title, description, icon, fields, columns }) => ({
        id,
        mark: id,
        title,
        lead: description,
        icon,
        fields,
        columns: columns === 2 ? 2 : 1,
        content: id === "general" && options.servers.length === 0 && <TileEmpty>{t("noServers")}</TileEmpty>,
      }))}
      marks={groups.map(({ id, title }) => ({ id, label: title }))}
      hidden={{ owner }}
      submit={t("create")}
    />
  );
}

/** The settings of a limit: one section shown, all of them saved together. */
export function LimitSettingsForm({ options, limit, only, onGroup }: { options: LimitOptions; limit: LimitView; only: string; onGroup: (id: string) => void }) {
  const t = useTranslations("room.form");
  return (
    <ActionForm
      action={updateLimit}
      groups={limitGroups(t, options, limit)}
      only={only}
      onGroup={onGroup}
      hidden={{ id: limit.id }}
      submit={t("save")}
    />
  );
}
