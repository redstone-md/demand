import { createLibrary, updateLibrary, type LibraryOptions, type LibraryView, type ServerChoice } from "@volt/api";
import { ArrowLeftRight, Boxes, Cpu, Library } from "lucide-react";
import { useTranslations } from "use-intl";

import { ActionForm, type FieldGroup } from "@/components/forms/action-form";
import { StepForm } from "@/components/forms/step-form";
import { TileEmpty } from "@/components/app/bento-tile";

const FIELD = "server.";

type Translate = ReturnType<typeof useTranslations<"libraries.form">>;

/** The sections both forms share: `library` fills them in, and is left out for a new one. */
export function libraryGroups(t: Translate, options: LibraryOptions, library?: LibraryView): FieldGroup[] {
  const inside = new Set(library?.servers.map(({ server }) => FIELD + server.id));
  const place = (server: ServerChoice) =>
    server.library
      ? t("taken", { library: server.library })
      : server.autoPlaced
        ? t("auto")
        : server.machine
          ? t("onMachine", { machine: server.machine })
          : t("noMachine");
  const groups: FieldGroup[] = [
    {
      id: "general",
      title: t("general"),
      description: t("generalText"),
      icon: Library,
      columns: 2,
      fields: [
        { name: "name", label: t("name"), defaultValue: library?.name },
        {
          name: "maxRunning",
          label: t("maxRunning"),
          hint: t("maxRunningHint", { max: options.maxRunning }),
          type: "number",
          min: 1,
          max: options.maxRunning,
          defaultValue: String(library?.maxRunning ?? 1),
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
        hint: place(server),
        required: false,
        disabled: Boolean(server.library),
        defaultValue: inside.has(server.field) ? "on" : undefined,
      })),
    },
    {
      id: "placement",
      title: t("placement"),
      description: t("placementText"),
      icon: Cpu,
      fields: [
        {
          name: "machine",
          label: t("machine"),
          hint: t("machineHint"),
          required: false,
          defaultValue: library?.machine?.id ?? "",
          options: [
            { value: "", label: t("anyMachine") },
            ...options.machines.map((machine) => ({
              value: machine.id,
              label: machine.online ? machine.name : t("offline", { name: machine.name }),
            })),
          ],
        },
      ],
    },
    {
      id: "access",
      title: t("access"),
      description: t("accessText"),
      icon: ArrowLeftRight,
      fields: [
        {
          name: "openSwap",
          label: t("openSwap"),
          hint: t("openSwapHint"),
          type: "checkbox",
          required: false,
          defaultValue: library?.openSwap ? "on" : undefined,
        },
      ],
    },
  ];
  return groups.filter((group) => group.fields.length > 0);
}

/** A new library of account `owner`, step by step. */
export function NewLibraryForm({ options, owner }: { options: LibraryOptions; owner: string }) {
  const t = useTranslations("libraries.form");
  const groups = libraryGroups(t, options);
  return (
    <StepForm
      action={createLibrary}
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

/** The settings of a library: one section shown, all of them saved together. */
export function LibrarySettingsForm({ options, library, only, onGroup }: { options: LibraryOptions; library: LibraryView; only: string; onGroup: (id: string) => void }) {
  const t = useTranslations("libraries.form");
  return (
    <ActionForm
      action={updateLibrary}
      groups={libraryGroups(t, options, library)}
      only={only}
      onGroup={onGroup}
      hidden={{ id: library.id }}
      submit={t("save")}
    />
  );
}
