import type { InviteLink } from "@volt/api";
import { useLocale, useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";

/** A fresh invite link to copy; it is shown only now, since only its hash is kept. */
export function InviteLinkBox({ link }: { link: InviteLink }) {
  const t = useTranslations("team");
  const common = useTranslations("common");
  const locale = useLocale();
  const date = new Date(link.expiresAt * 1000).toLocaleDateString(locale, {
    dateStyle: "medium",
    timeZone: "UTC",
  });
  return (
    <div role="status" className="grid min-w-0 grid-cols-[minmax(0,1fr)] gap-2 rounded-xl border border-primary/40 bg-primary/10 p-3 text-sm">
      <p className="break-words">{link.emailed ? t("invite.emailed", { email: link.email }) : t("invite.notEmailed")}</p>
      <div className="flex items-center gap-2">
        <code className="min-w-0 flex-1 truncate rounded-md bg-background px-2 py-1.5 font-mono text-xs">
          {link.link}
        </code>
        <CopyButton
          text={link.link}
          label={common("copy")}
          copiedLabel={common("copied")}
          failedLabel={common("copyFailed")}
        />
      </div>
      <p className="text-xs text-muted-foreground">{t("invite.expires", { date })}</p>
    </div>
  );
}
