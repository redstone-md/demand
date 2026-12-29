import type { CloudPlan, Market } from "@volt/api";
import { Cloud, Server, TriangleAlert } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { bestOwn, cheapest, formatCount, formatUsd, perHour } from "@/components/clouds/money";
import { useFormValues } from "@/components/forms/use-form-values";
import { formatBytes } from "@/components/machines/format";

/** Hours of play a day the monthly estimate assumes. */
const HOURS_A_DAY = 3;
const DAYS_A_MONTH = 30;
const MIB = 1024 * 1024;

interface CloudQuoteProps {
  plan: CloudPlan;
  memory: string;
  machine: string;
  market: Market;
  /** An automatic server that has a machine already: only the choice of the cloud changes what it costs. */
  placed?: boolean;
  /** The idle policy the form starts with, and whether the server has a backup to start from. */
  idlePolicy?: string;
  backsUp?: boolean;
}

/** Inside a server form: the machine automatic placement picks for the memory typed, and what it costs. */
export function CloudQuote({ plan, memory, machine, market, placed = false, idlePolicy = "", backsUp = false }: CloudQuoteProps) {
  const t = useTranslations("clouds.quote");
  const locale = useLocale();
  const [anchor, values] = useFormValues({ memory, machine, market, idlePolicy });
  const spot = values.market === "spot";
  const memoryMb = Number(values.memory) || 0;
  const only = values.machine === "cloud";
  const picks = values.machine === "auto" && !placed;
  const own = picks ? bestOwn(plan.own, memoryMb) : undefined;
  const quote = cheapest(plan.quotes, memoryMb, plan.overheadMb, spot ? "spot" : "ondemand");
  // Spot may turn out unpriced; the estimate then stays on the safe, on-demand side.
  const spotPrice = quote && perHour(quote, "spot");
  const hourly = (spot ? spotPrice : null) ?? quote?.runningPerHour ?? 0;
  const usd = (value: number) => formatUsd(value, locale);
  const released = backsUp && values.idlePolicy !== "sleep";
  // A released machine goes with its disk, which then bills only while the server runs.
  const disk = quote ? quote.diskPerMonth * (released ? HOURS_A_DAY / 24 : 1) : 0;
  const monthly = quote ? hourly * HOURS_A_DAY * DAYS_A_MONTH + disk : 0;
  // A kept disk bills while the machine sleeps too, so each hour of play carries its share.
  const perPlayHour = monthly / (HOURS_A_DAY * DAYS_A_MONTH);
  return (
    <div ref={anchor}>
      {own && (
        <section className="grid gap-1 rounded-xl border border-primary/40 bg-primary/10 p-4">
          <h3 className="flex items-center gap-2 font-semibold">
            <Server className="size-4" aria-hidden="true" /> {t("own", { name: own.name })}
          </h3>
          <p className="text-sm text-muted-foreground">
            {t("ownFree", { free: formatBytes(own.freeNowMb * MIB), total: formatBytes(own.totalMb * MIB) })}
          </p>
        </section>
      )}
      {(only || (picks && !own)) && (
        <section className="grid gap-3 rounded-xl border border-primary/40 bg-primary/10 p-4">
          <h3 className="flex items-center gap-2 font-semibold">
            <Cloud className="size-4" aria-hidden="true" /> {t("title")}
          </h3>
          {only && <p className="text-sm">{t("only")}</p>}
          {quote ? (
            <>
              <div className="grid gap-0.5">
                <p className="text-sm font-medium">
                  <span className="font-mono">{quote.machineType}</span> {t("pick", { account: quote.accountName, region: quote.region })}
                </p>
                <p className="text-xs text-muted-foreground">{t("specs", { cpus: quote.cpus, memory: formatBytes(quote.memoryMb * MIB) })}</p>
              </div>
              <ul className="grid gap-1 text-sm">
                <li>{t("running", { price: usd(hourly) })}</li>
                {spotPrice == null
                  ? spot && <li>{t("spotUnknown")}</li>
                  : <li className="text-muted-foreground">{t(spot ? "insteadOnDemand" : "insteadSpot", { price: usd(spot ? quote.runningPerHour : spotPrice) })}</li>}
                <li>{released ? t("released") : t("sleeping", { price: usd(quote.diskPerMonth) })}</li>
              </ul>
              <p className="text-sm text-muted-foreground">
                {t("monthly", { price: usd(monthly), hours: HOURS_A_DAY })}
                {quote.creditsLeft != null &&
                  ` ${t("credits", { credits: usd(quote.creditsLeft), hours: formatCount(quote.creditsLeft / perPlayHour, locale) })}`}
              </p>
              <p className="text-xs text-muted-foreground">{t(spot ? "spotNote" : "note")}</p>
            </>
          ) : (
            <p className="flex items-start gap-2 text-sm text-danger">
              <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
              {t("none", { memory: memoryMb, overhead: plan.overheadMb })}
            </p>
          )}
        </section>
      )}
    </div>
  );
}
