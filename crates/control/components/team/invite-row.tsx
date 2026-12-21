import { renewInvite, revokeInvite, type InviteLink, type InviteView } from "@volt/api";
import { Loader2, RefreshCw, X } from "lucide-react";
import { useState } from "react";
import { useLocale, useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";
import { useServerText } from "@/lib/i18n/server-text";

import { InviteLinkBox } from "./invite-link";
import { errorText } from "./rights";
import { RightsSummary } from "./rights-summary";

/** A pending invite. Only its hash is stored, so "New link" replaces the link to give one to copy. */
export function InviteRow({ invite }: { invite: InviteView }) {
  const t = useTranslations("team");
  const locale = useLocale();
  const router = useRouter();
  const [busy, setBusy] = useState<"renew" | "revoke">();
  const [link, setLink] = useState<InviteLink>();
  const [error, setError] = useState<string>();
  const text = useServerText();
  const expired = invite.expiresAt * 1000 < Date.now();
  const date = new Date(invite.expiresAt * 1000).toLocaleDateString(locale, {
    dateStyle: "medium",
    timeZone: "UTC",
  });

  const run = async (kind: "renew" | "revoke") => {
    setBusy(kind);
    setError(undefined);
    try {
      if (kind === "renew") setLink(await renewInvite({ id: invite.id }));
      else await revokeInvite({ id: invite.id });
      router.refresh();
    } catch (failure) {
      setError(text(errorText(failure)));
    } finally {
      setBusy(undefined);
    }
  };

  return (
    <li className="grid gap-3 py-4 first:pt-0 last:pb-0">
      <div className="flex flex-col gap-3 @xl:flex-row @xl:items-center">
        <div className="min-w-0 flex-1 space-y-1">
          <p className="truncate font-medium">{invite.email}</p>
          <RightsSummary rights={invite.rights} />
          <p className="text-xs text-muted-foreground">
            {expired ? t("pending.expired") : t("pending.expires", { date })}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            size="sm"
            title={t("pending.newLinkHint")}
            disabled={!!busy}
            onClick={() => run("renew")}
          >
            {busy === "renew" ? (
              <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" />
            ) : (
              <RefreshCw aria-hidden="true" />
            )}
            {t("pending.newLink")}
          </Button>
          <Button variant="outline" size="sm" disabled={!!busy} onClick={() => run("revoke")}>
            {busy === "revoke" ? (
              <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" />
            ) : (
              <X aria-hidden="true" />
            )}
            {t("pending.revoke")}
          </Button>
        </div>
      </div>
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
      {link && <InviteLinkBox link={link} />}
    </li>
  );
}
