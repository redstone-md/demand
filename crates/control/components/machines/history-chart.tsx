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
function rows(points: HistoryPoint[], range: HistoryRange, pick: HistoryChartProps["pick"]): Row[] {
  const step = STEP[range];
  const result: Row[] = [];
  points.forEach((point, index) => {
    const previous = points[index - 1];
    if (previous && point.at - previous.at >= 2 * step) {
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
  /** Average and peak of a point, in the chart's unit; no peak for a measure kept as its last value. */
  pick: (point: HistoryPoint) => [number, number | null];
  /** The top of the scale: 100 for percent, the total for bytes. */
  max: number;
  format: (value: number) => string;
  /** Shorter labels for the scale; `format` when left out. */
  axis?: (value: number) => string;
  labels: { average: string; peak: string; latest: string };
}

/**
 * One measure over time: a single-series area with a crosshair tooltip, and its average and peak (or latest value) above it.
 * The chart takes focus; arrow keys move the tooltip between points.
 */
export function HistoryChart({ title, points, range, locale, pick, max, format, axis, labels }: HistoryChartProps) {
  const data = rows(points, range, pick);
  const measured = data.filter((row): row is Row & { value: number } => row.value != null);
  const peaks = measured.flatMap((row) => (row.peak == null ? [] : [row.peak]));
  const average = measured.reduce((sum, row) => sum + row.value, 0) / measured.length;
  const summary: [string, number][] = !measured.length
    ? []
    : peaks.length
      ? [[labels.average, average], [labels.peak, Math.max(...peaks)]]
      : [[labels.latest, measured[measured.length - 1].value]];
  const long = range === "7d" || range === "30d";
  const tick = (ms: number) =>
    new Date(ms).toLocaleString(locale, long ? { month: "short", day: "numeric", timeZone: "UTC" } : { hour: "2-digit", minute: "2-digit", timeZone: "UTC" });
  const moment = (ms: number) =>
    new Date(ms).toLocaleString(locale, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit", timeZone: "UTC", timeZoneName: "short" });
  // The dark theme's chart green, and a darker green that keeps 3:1 against the light surface.
  const config = { value: { label: title, theme: { light: "#16a34a", dark: "var(--chart-1)" } } } satisfies ChartConfig;
  return (
    <figure className="flex min-w-0 flex-col gap-3">
      <figcaption className="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1 text-sm">
        <span className="font-medium">{title}</span>
        {summary.length > 0 && (
          <span className="text-muted-foreground tabular-nums">
            {summary.map(([label, value], index) => (
              <span key={label}>
                {index > 0 && " · "}
                {label} <span className="font-medium text-foreground">{format(value)}</span>
              </span>
            ))}
          </span>
        )}
      </figcaption>
      <ChartContainer config={config} className="aspect-auto h-40 w-full overflow-hidden">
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
                  {(row.peak == null ? [[title, row.value]] : [[labels.average, row.value], [labels.peak, row.peak]]).map(([label, value]) => (
                    <span key={label} className="flex justify-between gap-3">
                      <span className="text-muted-foreground">{label}</span>
                      <span className="font-mono tabular-nums">{format(Number(value))}</span>
                    </span>
                  ))}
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
