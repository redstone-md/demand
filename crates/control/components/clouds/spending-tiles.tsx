import type { SpendingView } from "@volt/api";
import { CalendarDays, CalendarRange, Coins, Gauge } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { formatCount, formatUsd } from "@/components/clouds/money";
import { MetricTile } from "@/components/machines/metric-tile";

/** Below a cent a day the pace says nothing about how long credits last. */
const MIN_PACE = 0.01;

/** Estimated spending of the owner's cloud machines and how long the credits last at this pace. */
export function SpendingTiles({ spending }: { spending: SpendingView }) {
  const t = useTranslations("clouds.spending");
  const locale = useLocale();
  const usd = (value: number) => formatUsd(value, locale);
  const credits = spending.accounts.reduce((sum, account) => sum + (account.credits ?? 0), 0);
  const left = spending.left;
  return (
    <section className="grid gap-3.5" aria-labelledby="cloud-spending">
      <div>
        <h2 id="cloud-spending" className="font-semibold">
          {t("title")}
        </h2>
        <p className="text-sm text-muted-foreground">{t("text")}</p>
      </div>
      <div className="grid grid-cols-2 gap-3.5 @4xl:grid-cols-4">
        <MetricTile label={t("week")} icon={CalendarDays} value={usd(spending.lastWeek)} detail={t("perDay", { price: usd(spending.perDay) })} />
        <MetricTile label={t("month")} icon={CalendarRange} value={usd(spending.lastMonth)} />
        <MetricTile
          label={t("now")}
          icon={Gauge}
          value={usd(spending.runningPerHour + spending.sleepingPerHour)}
          detail={t("nowValue", { running: usd(spending.runningPerHour), sleeping: usd(spending.sleepingPerHour) })}
        />
        <MetricTile
          label={t("left")}
          icon={Coins}
          value={left == null ? undefined : usd(left)}
          detail={
            left == null
              ? t("noCredits")
              : spending.perDay >= MIN_PACE
                ? t("daysLeft", { days: formatCount(left / spending.perDay, locale) })
                : t("noPace")
          }
          tone="remaining"
          percent={left == null || credits <= 0 ? undefined : (left / credits) * 100}
        />
      </div>
    </section>
  );
}
