import { createServer, updateServer, type EggForm, type MemoryLimits, type Server } from "@volt/api";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";
import type { FieldProps } from "@/components/forms/form-field";

interface ServerFormProps {
  egg: EggForm;
  memory: MemoryLimits;
  /** The server whose settings are edited; without it the form creates one. */
  server?: Server;
}

/** Name, image, memory and the egg's variables, for a new server or an existing one. */
export function ServerForm({ egg, memory, server }: ServerFormProps) {
  const t = useTranslations("servers.form");
  const singleImage = egg.images.length <= 1;
  const fields: Omit<FieldProps, "error">[] = [
    { name: "name", label: t("name"), defaultValue: server?.name ?? egg.name },
    ...(singleImage
      ? []
      : [
          {
            name: "image",
            label: t("image"),
            options: egg.images.map((image) => ({ value: image.reference, label: image.label })),
            defaultValue: server?.image ?? egg.images[0]?.reference,
          },
        ]),
    {
      name: "memory",
      label: t("memory"),
      type: "number",
      min: memory.min,
      max: memory.max,
      hint: t("memoryHint", { min: memory.min, max: memory.max }),
      defaultValue: String(server?.memoryMb ?? memory.default),
    },
    ...egg.variables.map((variable) => ({
      name: variable.field,
      label: variable.name,
      hint: variable.description || undefined,
      defaultValue: variable.value,
      required: variable.required && variable.editable,
      disabled: !variable.editable,
    })),
  ];
  const hidden = { image: singleImage ? (egg.images[0]?.reference ?? "") : undefined };
  return server ? (
    <ActionForm action={updateServer} fields={fields} hidden={{ ...hidden, id: server.id }} submit={t("save")} />
  ) : (
    <ActionForm action={createServer} fields={fields} hidden={{ ...hidden, egg: egg.id }} submit={t("create")} />
  );
}
