import type { HistoryPoint, HistoryRange } from "@volt/api";
import { Area, AreaChart, CartesianGrid, XAxis, YAxis } from "recharts";

import { ChartContainer, ChartTooltip, type ChartConfig } from "@/components/ui/chart";

/** Seconds one plotted point covers per range; matches the server's merge step. */
const STEP: Record<HistoryRange, number> = { "1h": 60, "6h": 120, "24h": 300, "7d": 3600, "30d": 10800 };

interface Row {
  at: number;
  value: number | null;
  peak: number | null;
}

/** Points as chart rows, with an empty row in every gap so the line breaks while the agent was away. */
function rows(points: HistoryPoint[], range: HistoryRange, pick: (point: HistoryPoint) => [number, number]): Row[] {
  const step = STEP[range];
  const result: Row[] = [];
  points.forEach((point, index) => {
    const previous = points[index - 1];
    if (previous && point.at - previous.at > 2 * step) {
      result.push({ at: (previous.at + step) * 1000, value: null, peak: null });
    }
    const [value, peak] = pick(point);
    result.push({ at: point.at * 1000, value, peak });
  });
  return result;
}

interface HistoryChartProps {
  title: string;
  points: HistoryPoint[];
  range: HistoryRange;
  locale: string;
  /** Average and peak of a point, in the chart's unit. */
  pick: (point: HistoryPoint) => [number, number];
  /** The top of the scale: 100 for percent, the total for bytes. */
  max: number;
  format: (value: number) => string;
  /** Shorter labels for the scale; `format` when left out. */
  axis?: (value: number) => string;
  labels: { average: string; peak: string };
}

/** One measure over time: a single-series area with a crosshair tooltip, average and peak above it. */
export function HistoryChart({ title, points, range, locale, pick, max, format, axis, labels }: HistoryChartProps) {
  const data = rows(points, range, pick);
  const measured = data.filter((row): row is Row & { value: number; peak: number } => row.value != null);
  const average = measured.length ? measured.reduce((sum, row) => sum + row.value, 0) / measured.length : undefined;
  const peak = measured.length ? Math.max(...measured.map((row) => row.peak)) : undefined;
  const long = range === "7d" || range === "30d";
  const tick = (ms: number) =>
    new Date(ms).toLocaleString(locale, long ? { month: "short", day: "numeric", timeZone: "UTC" } : { hour: "2-digit", minute: "2-digit", timeZone: "UTC" });
  const moment = (ms: number) =>
    new Date(ms).toLocaleString(locale, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit", timeZone: "UTC", timeZoneName: "short" });
  // The dark theme's chart green, and a darker green that keeps 3:1 against the light surface.
  const config = { value: { label: title, theme: { light: "#16a34a", dark: "var(--chart-1)" } } } satisfies ChartConfig;
  const summary = average == null ? title : `${title}: ${labels.average} ${format(average)}, ${labels.peak} ${format(peak ?? 0)}`;
  return (
    <figure className="flex min-w-0 flex-col gap-3">
      <figcaption className="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1 text-sm">
        <span className="font-medium">{title}</span>
        {average != null && (
          <span className="text-muted-foreground tabular-nums">
            {labels.average} <span className="font-medium text-foreground">{format(average)}</span> · {labels.peak}{" "}
            <span className="font-medium text-foreground">{format(peak ?? 0)}</span>
          </span>
        )}
      </figcaption>
      <ChartContainer config={config} className="aspect-auto h-40 w-full" role="img" aria-label={summary}>
        <AreaChart data={data} margin={{ top: 4, right: 4, bottom: 0, left: 0 }}>
          <CartesianGrid vertical={false} />
          <XAxis
            dataKey="at"
            type="number"
            scale="time"
            domain={["dataMin", "dataMax"]}
            tickFormatter={tick}
            tickLine={false}
            axisLine={false}
            minTickGap={32}
          />
          <YAxis
            domain={[0, max]}
            tickFormatter={axis ?? format}
            tickLine={false}
            axisLine={false}
            width={64}
            ticks={[0, max / 2, max]}
          />
          <ChartTooltip
            cursor={{ strokeWidth: 1 }}
            content={({ active, payload }) => {
              const row = payload?.[0]?.payload as Row | undefined;
              if (!active || !row || row.value == null) return null;
              return (
                <div className="grid min-w-36 gap-1 rounded-lg border bg-background px-2.5 py-1.5 text-xs shadow-xl">
                  <span className="font-medium">{moment(row.at)}</span>
                  <span className="flex justify-between gap-3">
                    <span className="text-muted-foreground">{labels.average}</span>
                    <span className="font-mono tabular-nums">{format(row.value)}</span>
                  </span>
                  <span className="flex justify-between gap-3">
                    <span className="text-muted-foreground">{labels.peak}</span>
                    <span className="font-mono tabular-nums">{format(row.peak ?? row.value)}</span>
                  </span>
                </div>
              );
            }}
          />
          <Area
            dataKey="value"
            type="linear"
            stroke="var(--color-value)"
            strokeWidth={2}
            fill="var(--color-value)"
            fillOpacity={0.1}
            connectNulls={false}
            isAnimationActive={false}
            dot={false}
            activeDot={{ r: 4, strokeWidth: 2, stroke: "var(--card)" }}
          />
        </AreaChart>
      </ChartContainer>
    </figure>
  );
}
