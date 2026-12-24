import { revokePlayerInvite, type PlayerInviteView } from "@volt/api";
import { Trash2 } from "lucide-react";
import { useState } from "react";
import { useFormatter, useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { useInviteText } from "@/components/servers/launcher/people/use-invite-text";
import { useNotify } from "@/components/servers/plugins/toasts";
import { Button } from "@/components/ui/button";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** An invite that still works, ready to be sent again. */
export function InviteRow({ invite, address, onChanged }: { invite: PlayerInviteView; address: string; onChanged: () => Promise<void> }) {
  const t = useTranslations("launcher.people");
  const format = useFormatter();
  const notify = useNotify();
  const actionMessage = useActionMessage();
  const text = useInviteText(address);
  const [pending, setPending] = useState(false);
  const date = format.dateTime(new Date(invite.expiresAt * 1000), { day: "numeric", month: "short" });
  const revoke = async () => {
    setPending(true);
    try {
      await revokePlayerInvite({ id: invite.id });
      await onChanged();
    } catch (failure) {
      notify({ title: actionMessage(failure) ?? "", variant: "destructive" });
    } finally {
      setPending(false);
    }
  };
  return (
    <li className="flex min-w-0 items-center gap-2 px-5 py-2 @xl:px-6">
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-medium">{invite.name ?? t("anyone")}</p>
        <p className="truncate text-xs text-muted-foreground">
          <span className="font-mono">{invite.code}</span> · {invite.name ? "" : `${t("uses", { count: invite.usesLeft })}, `}
          {t("until", { date })}
        </p>
      </div>
      <CopyButton text={text(invite)} label={t("copyInvite")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} className="border-0 bg-transparent" />
      <Button size="icon" variant="ghost" disabled={pending} onClick={() => void revoke()} aria-label={t("revoke")} title={t("revoke")}>
        <Trash2 />
      </Button>
    </li>
  );
}
