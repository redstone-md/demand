import type { ServerView, UsagePoint } from "@volt/api";
import { ArrowDownUp, Cpu, HardDrive, MemoryStick, Network, type LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { UsageBar } from "@/components/app/usage-bar";
import { formatBytes } from "@/components/machines/format";
import { Ticker } from "@/components/motion/ticker";
import { runLabel } from "@/components/servers/run-badge";
import { cn } from "@/lib/utils";

import { formatCpus, formatRate, formatSize, isMeasured, memoryIsShort } from "./format";
import { UsageChart, type Series } from "./usage-chart";
import { useUsage } from "./use-usage";

const SINGLE = "var(--link)";
const IN = "var(--traffic-in)";
const OUT = "var(--traffic-out)";
/** Traffic below this reads as a flat line: 64 KiB a second. */
const QUIET = 65_536;

function Tile({ icon: Icon, label, className, children }: { icon: LucideIcon; label: string; className?: string; children: ReactNode }) {
  return (
    <section className={cn("flex min-w-0 flex-col gap-1.5 rounded-2xl border bg-card px-3.5 py-3 @4xl:px-4", className)}>
      <header className="flex items-center gap-2 text-sm text-muted-foreground">
        <Icon className="size-4" aria-hidden="true" />
        <h2>{label}</h2>
      </header>
      {children}
    </section>
  );
}

function Figure({ value, of, danger }: { value: string | undefined; of?: string; danger?: boolean }) {
  return (
    <p className={cn("truncate text-lg leading-8 font-semibold @4xl:text-xl tracking-tight tabular-nums", danger && "text-danger")}>
      {value === undefined ? "—" : <Ticker value={value} />}
      {of && <span className="ml-1 text-xs font-normal tracking-normal text-muted-foreground">{of}</span>}
    </p>
  );
}

/** Two directions of one traffic, which share a chart: the coloured dots name its lines. */
function Traffic({ point, points, series }: { point: UsagePoint | undefined; points: UsagePoint[]; series: [Series, Series] }) {
  return (
    <>
      <dl className="grid h-8 text-xs leading-4">
        {series.map(({ label, color, pick }) => (
          <div key={label} className="flex min-w-0 items-center gap-1.5">
            <i className="size-2 shrink-0 rounded-full" style={{ background: color }} aria-hidden="true" />
            <dt className="truncate text-muted-foreground">{label}</dt>
            <dd className="ml-auto font-semibold whitespace-nowrap tabular-nums">{point ? formatRate(pick(point)) : "—"}</dd>
          </div>
        ))}
      </dl>
      <UsageChart points={points} series={series} top={QUIET} format={formatRate} />
    </>
  );
}

/** What the running server uses now, with the last ten minutes of each measure; nothing while it does not run. */
export function UsageStrip({ server, machine }: { server: ServerView; machine: string }) {
  const t = useTranslations("servers.usage");
  const running = isMeasured(runLabel(server));
  const usage = useUsage(server.id, running);
  if (!running) return null;
  if (usage?.outdated) {
    return (
      <p className="shrink-0 rounded-2xl border bg-card px-4 py-3 text-sm text-muted-foreground">
        {t.rich("outdated", {
          machine,
          link: (text) => (
            <Link href="/machines" className="font-medium text-link underline-offset-4 hover:underline">
              {text}
            </Link>
          ),
        })}
      </p>
    );
  }
  const points = usage?.points ?? [];
  const point = points.at(-1);
  const limit = usage?.memoryLimitBytes ?? undefined;
  const disk = usage?.diskBytes ?? undefined;
  const free = usage?.diskFreeBytes ?? undefined;
  const uncounted = point && point.read == null && point.written == null;
  return (
    <div role="group" aria-label={t("label")} className="grid shrink-0 grid-cols-2 gap-3.5 @4xl:grid-cols-5">
      <Tile icon={Cpu} label={t("cpu")}>
        <Figure value={point && formatCpus(point.cpus)} of={usage?.cpus ? t("of", { total: formatCpus(usage.cpus) }) : undefined} />
        <UsageChart points={points} series={[{ label: t("cpu"), color: SINGLE, pick: (one) => one.cpus }]} top={1} format={formatCpus} />
      </Tile>
      <Tile icon={MemoryStick} label={t("memory")}>
        <Figure value={point && formatSize(point.memoryBytes)} of={limit ? t("of", { total: formatBytes(limit) }) : undefined} danger={memoryIsShort(point, usage)} />
        <UsageChart points={points} series={[{ label: t("memory"), color: SINGLE, pick: (one) => one.memoryBytes }]} top={limit ?? 1} format={formatSize} />
      </Tile>
      <Tile icon={HardDrive} label={t("disk")} className="@max-4xl:order-last @max-4xl:col-span-2">
        <Figure value={disk === undefined ? undefined : formatSize(disk)} />
        <div className="mt-auto grid gap-1.5 pb-1">
          {disk !== undefined && free !== undefined && <UsageBar label={t("disk")} percent={(disk / Math.max(1, disk + free)) * 100} />}
          <p className="truncate text-xs text-muted-foreground tabular-nums">{disk !== undefined ? free !== undefined && t("free", { free: formatBytes(free) }) : point && t("measuring")}</p>
        </div>
      </Tile>
      <Tile icon={ArrowDownUp} label={t("io")}>
        {uncounted ? (
          <p className="my-auto text-sm text-muted-foreground">{t("uncounted")}</p>
        ) : (
          <Traffic point={point} points={points} series={[{ label: t("read"), color: IN, pick: (one) => one.read }, { label: t("written"), color: OUT, pick: (one) => one.written }]} />
        )}
      </Tile>
      <Tile icon={Network} label={t("network")}>
        <Traffic point={point} points={points} series={[{ label: t("received"), color: IN, pick: (one) => one.received }, { label: t("sent"), color: OUT, pick: (one) => one.sent }]} />
      </Tile>
    </div>
  );
}
