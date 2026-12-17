import { setCloudCredits, type AccountSpendView, type AccountView } from "@volt/api";
import { Coins } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { formatUsd } from "@/components/clouds/money";
import { ActionForm } from "@/components/forms/action-form";

/** `YYYY-MM-DD` of Unix seconds, in UTC, as a date input wants it. */
const dateValue = (seconds?: number | null) => (seconds ? new Date(seconds * 1000).toISOString().slice(0, 10) : "");

/** The credits of each account, which the owner enters from the cloud's billing console. */
export function CreditsList({ accounts, spending }: { accounts: AccountView[]; spending: AccountSpendView[] }) {
  const t = useTranslations("clouds.credits");
  const locale = useLocale();
  const usd = (value: number) => formatUsd(value, locale);
  return (
    <BentoTile title={t("title")} icon={Coins}>
      <p className="text-sm text-muted-foreground">{t("text")}</p>
      <ul className="grid gap-5">
        {accounts.map((account) => {
          const spend = spending.find((item) => item.accountId === account.id);
          const summary =
            spend?.credits == null
              ? t("none")
              : [
                  t("left", { left: usd(spend.left ?? 0), credits: usd(spend.credits) }),
                  spend.expiresAt ? t("expiresOn", { date: dateValue(spend.expiresAt) }) : "",
                ]
                  .filter(Boolean)
                  .join(" · ");
          return (
            <li key={account.id} className="grid gap-3 border-t pt-4 first:border-t-0 first:pt-0">
              <div>
                <p className="text-sm font-medium">{account.name}</p>
                <p className="text-xs text-muted-foreground">{summary}</p>
              </div>
              <ActionForm
                action={setCloudCredits}
                submit={t("save")}
                variant="outline"
                hidden={{ account: account.id }}
                fields={[
                  {
                    name: "credits",
                    label: t("amount"),
                    hint: t("amountHint"),
                    required: false,
                    // Saving starts a new baseline, so the field holds what is left, not what was first entered.
                    defaultValue: spend?.left == null ? "" : spend.left.toFixed(2),
                  },
                  { name: "expires", label: t("expires"), type: "date", required: false, defaultValue: dateValue(spend?.expiresAt) },
                ]}
              />
            </li>
          );
        })}
      </ul>
    </BentoTile>
  );
}
