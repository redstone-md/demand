import { removeMember, type MemberView, type ServerOption } from "@volt/api";
import { Lock, Pencil, Trash2 } from "lucide-react";
import { useState } from "react";
import { useLocale, useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { UserAvatar } from "@/components/app/user-avatar";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";

import { MemberEditor } from "./member-editor";
import { errorText } from "./rights";
import { RightsSummary } from "./rights-summary";

interface MemberRowProps {
  member: MemberView;
  servers: ServerOption[];
  canGrantOwnership: boolean;
}

/** One member: who, what they reach, when they were last seen; edit and remove unless the account is protected. */
export function MemberRow({ member, servers, canGrantOwnership }: MemberRowProps) {
  const t = useTranslations("team");
  const locale = useLocale();
  const router = useRouter();
  const [editing, setEditing] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  const text = useServerText();
  const seen = member.lastSeenAt
    ? t("members.lastSeen", {
        date: new Date(member.lastSeenAt * 1000).toLocaleString(locale, {
          dateStyle: "medium",
          timeStyle: "short",
        }),
      })
    : t("members.never");

  const remove = async () => {
    setPending(true);
    setError(undefined);
    try {
      await removeMember({ id: member.grantId });
      setConfirm(false);
      router.refresh();
    } catch (failure) {
      setError(text(errorText(failure)));
    } finally {
      setPending(false);
    }
  };

  return (
    <li className="flex flex-col gap-3 py-4 first:pt-0 last:pb-0 @xl:flex-row @xl:items-center">
      <div className="flex min-w-0 flex-1 items-start gap-3">
        <UserAvatar user={member} />
        <div className="min-w-0 flex-1 space-y-1">
          <p className="truncate font-medium">
            {member.name} <span className="font-normal text-muted-foreground">{member.email}</span>
          </p>
          <RightsSummary rights={member.rights} />
          <p className="text-xs text-muted-foreground">{seen}</p>
          {member.protected && (
            <p className="flex items-center gap-1.5 text-xs text-muted-foreground">
              <Lock className="size-3.5 shrink-0" aria-hidden="true" />
              {text(member.protected)}
            </p>
          )}
        </div>
      </div>
      {!member.protected && (
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" size="sm" onClick={() => setEditing(true)}>
            <Pencil aria-hidden="true" />
            {t("members.edit")}
          </Button>
          <Button variant="outline" size="sm" onClick={() => setConfirm(true)}>
            <Trash2 aria-hidden="true" />
            {t("members.remove")}
          </Button>
        </div>
      )}
      {editing && (
        <MemberEditor
          member={member}
          servers={servers}
          canGrantOwnership={canGrantOwnership}
          open={editing}
          onClose={() => setEditing(false)}
        />
      )}
      <ConfirmDialog
        open={confirm}
        title={t("members.removeTitle", { name: member.name })}
        text={t("members.removeText")}
        confirm={t("members.remove")}
        cancel={t("members.cancel")}
        pending={pending}
        error={error}
        destructive
        onClose={() => setConfirm(false)}
        onConfirm={remove}
      />
    </li>
  );
}
