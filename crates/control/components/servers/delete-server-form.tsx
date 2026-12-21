import { deleteServer } from "@volt/api";
import { useTranslations } from "use-intl";

import { DeleteForm } from "@/components/forms/delete-form";

/** The danger-zone delete button: asks first, since a deleted server's files on the machine are gone. */
export function DeleteServerForm({ id, name }: { id: string; name: string }) {
  const t = useTranslations("servers");
  return (
    <DeleteForm
      action={deleteServer}
      id={id}
      text={t("sections.danger.delete", { name })}
      title={t("sections.danger.confirmTitle", { name })}
      button={t("detail.delete")}
    />
  );
}
