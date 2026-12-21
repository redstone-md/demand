import { createLibrary, updateLibrary, type LibraryOptions, type LibraryView, type ServerChoice } from "@volt/api";
import { ArrowLeftRight, Boxes, Cpu, Library } from "lucide-react";
import { useTranslations } from "use-intl";

import { ActionForm, type FieldGroup } from "@/components/forms/action-form";
import { TileEmpty } from "@/components/app/bento-tile";

const FIELD = "server.";

/** Creates a library of account `owner`, or changes `library`. */
export function LibraryForm({ options, owner, library }: { options: LibraryOptions; owner?: string; library?: LibraryView }) {
  const t = useTranslations("libraries.form");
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
  const note = options.servers.length === 0 ? <TileEmpty>{t("noServers")}</TileEmpty> : null;
  const shown = groups.filter((group) => group.fields.length > 0);
  return library ? (
    <ActionForm action={updateLibrary} groups={shown} hidden={{ id: library.id }} submit={t("save")}>
      {note}
    </ActionForm>
  ) : (
    <ActionForm action={createLibrary} groups={shown} hidden={{ owner }} submit={t("create")}>
      {note}
    </ActionForm>
  );
}
