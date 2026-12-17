import { removeCloudAccount, type AccountView } from "@volt/api";
import { KeyRound, X } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { Button } from "@/components/ui/button";

/** Connected cloud accounts; one with no machines left can be removed. */
export function AccountList({ accounts }: { accounts: AccountView[] }) {
  const t = useTranslations("clouds");
  return (
    <ul className="divide-y">
      {accounts.map((account) => (
        <li key={account.id} className="flex items-center gap-3 py-2.5 first:pt-0 last:pb-0">
          <KeyRound className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
          <div className="min-w-0 flex-1">
            <p className="truncate text-sm font-medium">{account.name}</p>
            <p className="truncate text-xs text-muted-foreground">
              {t(`provider.${account.provider}`)} · <span className="font-mono">{account.region}</span> · {t("keyHint", { hint: account.keyHint })}
            </p>
          </div>
          <Form action={removeCloudAccount}>
            <input type="hidden" name="id" value={account.id} />
            <Button
              type="submit"
              variant="ghost"
              size="icon"
              className="size-8 text-muted-foreground hover:bg-destructive/15 hover:text-foreground"
              aria-label={t("removeAccount", { name: account.name })}
              title={t("removeAccount", { name: account.name })}
            >
              <X />
            </Button>
          </Form>
        </li>
      ))}
    </ul>
  );
}
