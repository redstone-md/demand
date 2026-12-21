import { revokeToken, type TokenView } from "@volt/api";
import { KeyRound, X } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { formatMoment } from "@/components/machines/format";
import { Button } from "@/components/ui/button";
import { OwnerBadge } from "@/components/team/owner-badge";

/** Join commands that were shown but not used yet; each can be revoked. */
export function PendingTokens({ tokens }: { tokens: TokenView[] }) {
  const t = useTranslations("machines.pending");
  const locale = useLocale();
  return (
    <section className="grid gap-3 rounded-2xl border border-dashed p-5" aria-labelledby="pending-tokens">
      <div>
        <h2 id="pending-tokens" className="font-semibold">
          {t("title")}
        </h2>
        <p className="text-sm text-muted-foreground">{t("text")}</p>
      </div>
      <ul className="divide-y">
        {tokens.map((token) => (
          <li key={token.id} className="flex items-center gap-3 py-2.5 first:pt-0 last:pb-0">
            <KeyRound className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
            <div className="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
              <span className="min-w-0 flex-1 basis-40 truncate text-sm font-medium">{token.name}</span>
              <OwnerBadge owner={token.owner} />
              <span className="text-xs text-muted-foreground">{t("expires", { time: formatMoment(token.expiresAt, locale) })}</span>
            </div>
            <Form action={revokeToken}>
              <input type="hidden" name="id" value={token.id} />
              <Button
                type="submit"
                variant="ghost"
                size="icon"
                className="size-8 text-muted-foreground hover:bg-destructive/15 hover:text-foreground"
                aria-label={t("revoke", { name: token.name })}
                title={t("revoke", { name: token.name })}
              >
                <X />
              </Button>
            </Form>
          </li>
        ))}
      </ul>
    </section>
  );
}
