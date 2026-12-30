import type { UsagePoint } from "@volt/api";
import { useLocale } from "use-intl";
import { Area, AreaChart, XAxis, YAxis } from "recharts";

import { ChartContainer, ChartTooltip, type ChartConfig } from "@/components/ui/chart";

/** Measurements further apart than this have a gap between them. */
const GAP_MS = 15_000;

export interface Series {
  label: string;
  color: string;
  pick: (point: UsagePoint) => number | null | undefined;
}

interface UsageChartProps {
  points: UsagePoint[];
  series: Series[];
  /** The scale ends at least here, so noise near zero stays low. */
  top: number;
  format: (value: number) => string;
}

type Row = { at: number } & Record<string, number | null>;

function rows(points: UsagePoint[], series: Series[]): Row[] {
  return points.flatMap((point, index) => {
    const row: Row = { at: point.at };
    series.forEach((one, key) => (row[`s${key}`] = one.pick(point) ?? null));
    const previous = points[index - 1];
    return previous && point.at - previous.at > GAP_MS ? [{ at: previous.at + 1 } as Row, row] : [row];
  });
}

/** The last ten minutes of one measure, without axes: the figure is above it, and the pointer reads the rest. */
export function UsageChart({ points, series, top, format }: UsageChartProps) {
  const locale = useLocale();
  const config = Object.fromEntries(series.map(({ label, color }, key) => [`s${key}`, { label, color }])) satisfies ChartConfig;
  return (
    <ChartContainer config={config} className="aspect-auto h-10 w-full">
      <AreaChart data={rows(points, series)} margin={{ top: 3, right: 0, bottom: 1, left: 0 }}>
        <XAxis dataKey="at" type="number" domain={["dataMin", "dataMax"]} hide />
        <YAxis domain={[0, (highest: number) => Math.max(top, highest)]} hide />
        <ChartTooltip
          cursor={{ strokeWidth: 1 }}
          allowEscapeViewBox={{ y: true }}
          wrapperStyle={{ zIndex: 20 }}
          content={({ active, payload }) => {
            const row = payload?.[0]?.payload as Row | undefined;
            if (!active || !row) return null;
            return (
              <div className="grid gap-1 rounded-lg border bg-popover px-2.5 py-1.5 text-xs whitespace-nowrap shadow-xl">
                <span className="text-muted-foreground tabular-nums">{new Date(row.at).toLocaleTimeString(locale)}</span>
                {series.map(({ label, color }, key) => (
                  <span key={label} className="flex items-center gap-1.5">
                    <i className="size-2 rounded-full" style={{ background: color }} aria-hidden="true" />
                    <span className="text-muted-foreground">{label}</span>
                    <span className="ml-auto pl-2 font-medium text-foreground tabular-nums">{row[`s${key}`] == null ? "—" : format(row[`s${key}`]!)}</span>
                  </span>
                ))}
              </div>
            );
          }}
        />
        {series.map(({ label }, key) => (
          <Area
            key={label}
            dataKey={`s${key}`}
            type="linear"
            stroke={`var(--color-s${key})`}
            strokeWidth={2}
            fill={`var(--color-s${key})`}
            fillOpacity={0.12}
            isAnimationActive={false}
            dot={false}
            activeDot={{ r: 3.5, strokeWidth: 2, stroke: "var(--card)" }}
          />
        ))}
      </AreaChart>
    </ChartContainer>
  );
}
