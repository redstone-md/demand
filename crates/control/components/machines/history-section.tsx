import type { HistoryPoint, HistoryRange, MachineFacts } from "@volt/api";
import { ChartLine } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { formatBytes } from "@/components/machines/format";
import { HistoryChart } from "@/components/machines/history-chart";
import { cn } from "@/lib/utils";

const RANGES: HistoryRange[] = ["1h", "6h", "24h", "7d", "30d"];

interface HistorySectionProps {
  machineId: string;
  facts: MachineFacts;
  range: HistoryRange;
  points: HistoryPoint[];
}

/** CPU, memory and disk over the chosen period, with links that switch the period. */
export function HistorySection({ machineId, facts, range, points }: HistorySectionProps) {
  const t = useTranslations("machines.detail");
  const locale = useLocale();
  const labels = { average: t("average"), peak: t("peak"), latest: t("latest") };
  const percent = (value: number) => `${Math.round(value)}%`;
  const shared = { points, range, locale, labels };
  const periods = (
    <nav aria-label={t("rangeLabel")} className="flex w-fit max-w-full flex-wrap gap-1 rounded-lg border bg-muted/40 p-1 text-sm">
      {RANGES.map((value) => (
        <Link
          key={value}
          href={`/machines/${machineId}?range=${value}`}
          aria-current={value === range ? "page" : undefined}
          className={cn(
            "rounded-md px-2.5 py-1 font-medium tabular-nums transition-colors focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none",
            value === range ? "bg-background text-foreground shadow-sm" : "text-muted-foreground hover:text-foreground",
          )}
        >
          {t(`ranges.${value}`)}
        </Link>
      ))}
    </nav>
  );
  return (
    <BentoTile title={t("history")} icon={ChartLine} controls={periods}>
      {points.length === 0 ? (
        <TileEmpty>{t("historyEmpty")}</TileEmpty>
      ) : (
        <div className="grid gap-x-8 gap-y-6 @4xl:grid-cols-3">
          <HistoryChart
            {...shared}
            title={t("cpu")}
            pick={(point) => [point.cpu * 100, point.cpuPeak * 100]}
            max={100}
            format={percent}
          />
          <HistoryChart
            {...shared}
            title={t("memory")}
            pick={(point) => [point.memoryUsed, point.memoryPeak]}
            max={facts.memoryBytes}
            format={(value) => formatBytes(value)}
            axis={(value) => formatBytes(value, 0)}
          />
          <HistoryChart
            {...shared}
            title={t("disk")}
            pick={(point) => [point.diskUsed, null]}
            max={facts.diskBytes}
            format={(value) => formatBytes(value)}
            axis={(value) => formatBytes(value, 0)}
          />
        </div>
      )}
    </BentoTile>
  );
}
