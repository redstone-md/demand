import { deleteServer } from "@volt/api";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { DeleteForm } from "@/components/forms/delete-form";
import { BackupsChoice } from "@/components/servers/backups-choice";

/** The danger-zone delete button: asks first, since a deleted server's files on the machine are gone, and
 * whether its backups go too. */
export function DeleteServerForm({ id, name }: { id: string; name: string }) {
  const t = useTranslations("servers");
  const [backups, setBackups] = useState(false);
  return (
    <DeleteForm
      action={deleteServer}
      id={id}
      text={t("sections.danger.delete", { name })}
      title={t("sections.danger.confirmTitle", { name })}
      button={t("detail.delete")}
      question={t("sections.danger.confirmText")}
      confirm={backups ? t("sections.danger.backups.confirm") : undefined}
      hidden={{ deleteBackups: backups ? "on" : undefined }}
      onClose={() => setBackups(false)}
    >
      {(pending) => <BackupsChoice serverId={id} checked={backups} disabled={pending} onChange={setBackups} />}
    </DeleteForm>
  );
}
