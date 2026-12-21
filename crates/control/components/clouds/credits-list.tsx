import { setCloudCredits, type AccountSpendView, type AccountView } from "@volt/api";
import { ChevronDown, Coins } from "lucide-react";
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
      <ul className="grid">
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
            <li key={account.id} className="border-t py-3 first:border-t-0 first:pt-0 last:pb-0">
              <details className="group">
                <summary className="flex cursor-pointer list-none items-center gap-3 rounded-md outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 [&::-webkit-details-marker]:hidden">
                  <div className="min-w-0 flex-1">
                    <p className="truncate text-sm font-medium" title={account.name}>
                      {account.name}
                    </p>
                    <p className="text-xs text-muted-foreground">{summary}</p>
                  </div>
                  <ChevronDown
                    className="size-4 shrink-0 text-muted-foreground transition-transform group-open:rotate-180 motion-reduce:transition-none"
                    aria-hidden="true"
                  />
                </summary>
                <div className="pt-4">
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
                      {
                        name: "expires",
                        label: t("expires"),
                        type: "date",
                        required: false,
                        defaultValue: dateValue(spend?.expiresAt),
                      },
                    ]}
                  />
                </div>
              </details>
            </li>
          );
        })}
      </ul>
    </BentoTile>
  );
}
