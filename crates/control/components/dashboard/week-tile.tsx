import { useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { cn } from "@/lib/utils";

const days = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"] as const;

/** Hours played per weekday; the busiest day is drawn in the first chart colour. Screen readers get the hours as text. */
export function WeekTile({ hours = [0, 0, 0, 0, 0, 0, 0] }: { hours?: number[] }) {
  const t = useTranslations("dashboard.week");
  const total = hours.reduce((sum, h) => sum + h, 0);
  const peak = Math.max(...hours);
  return (
    <BentoTile>
      <header className="flex items-baseline justify-between gap-3">
        <h2 className="text-base font-semibold">{t("title")}</h2>
        <span className="font-mono text-xl tabular-nums">{t("hours", { hours: Math.round(total) })}</span>
      </header>
      <div className="flex h-24 items-end gap-2" aria-hidden="true">
        {hours.map((h, index) => (
          <div
            key={days[index]}
            className={cn("flex-1 rounded-md", peak > 0 && h === peak ? "bg-chart-1" : "bg-foreground/15")}
            style={{ height: `${peak > 0 ? Math.max(6, (h / peak) * 100) : 6}%` }}
          />
        ))}
      </div>
      <p className="sr-only">
        {days.map((day, index) => `${t(day)} ${t("hours", { hours: Math.round(hours[index] ?? 0) })}`).join(", ")}
      </p>
      <div className="flex justify-between font-mono text-xs text-muted-foreground" aria-hidden="true">
        {days.map((day) => (
          <span key={day}>{t(day)}</span>
        ))}
      </div>
      {total === 0 && <p className="text-sm text-muted-foreground">{t("empty")}</p>}
    </BentoTile>
  );
}
