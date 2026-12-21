import type { Market, OfferView, QuoteView } from "@volt/api";
import { useLocale, useTranslations } from "use-intl";

import { formatUsd, perHour } from "@/components/clouds/money";

/** The on-demand and spot choices of a select, each with its hourly price where one is known. */
export function useMarketOptions(): (priced?: OfferView | QuoteView) => { value: Market; label: string }[] {
  const t = useTranslations("clouds.market");
  const locale = useLocale();
  return (priced) =>
    (["ondemand", "spot"] as const).map((value) => {
      if (!priced) return { value, label: t(value) };
      const price = perHour(priced, value);
      return { value, label: price == null ? t("unpriced", { name: t(value) }) : t("priced", { name: t(value), price: formatUsd(price, locale) }) };
    });
}
