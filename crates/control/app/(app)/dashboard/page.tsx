import { resendVerification, type PageProps } from "@volt/api";
import { Boxes, Coins, Cpu, HardDrive, Plus, Users } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { Page } from "@/components/app/page";
import { formatUsd } from "@/components/clouds/money";
import { ChecklistTile } from "@/components/dashboard/checklist-tile";
import { HeroTile } from "@/components/dashboard/hero-tile";
import { MachinesTile } from "@/components/dashboard/machines-tile";
import { ServersShelf } from "@/components/dashboard/servers-shelf";
import { ActionForm } from "@/components/forms/action-form";
import { MetricTile } from "@/components/machines/metric-tile";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { runLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Overview" };

/** The overview: setup steps for a new account, then what runs, who plays, where it runs and what it costs. */
export default function DashboardPage({ data }: PageProps<"/dashboard">) {
  const t = useTranslations("dashboard");
  const locale = useLocale();
  useAutoRefresh(2 * HEARTBEAT_SECONDS);
  const { viewer, servers, total, machines, backups, checklist, spending } = data;
  const online = servers.filter((server) => runLabel(server) === "online").length;
  const players = servers.reduce((sum, server) => sum + (server.players?.online ?? 0), 0);
  const connected = machines.filter((machine) => machine.online).length;
  const started = total > 0;
  return (
    <Page
      title={t("title", { name: viewer.name })}
      description={started ? t("leadStarted") : t("lead")}
      actions={
        <>
          <Button asChild variant="outline">
            <Link href="/machines/new">
              <Cpu /> {t("addMachine")}
            </Link>
          </Button>
          <Button asChild>
            <Link href="/servers/new">
              <Plus /> {t("newServer")}
            </Link>
          </Button>
        </>
      }
    >
      {!viewer.emailVerified && (
        <section className="flex flex-wrap items-center justify-between gap-4 rounded-2xl border border-primary/40 bg-primary/10 p-4 @xl:px-6">
          <p className="min-w-0 flex-1 basis-72 text-sm break-words">
            <strong className="font-semibold">{t("verifyTitle")}.</strong>{" "}
            <span className="text-muted-foreground">{t("verifyText", { email: viewer.email })}</span>
          </p>
          <ActionForm action={resendVerification} fields={[]} submit={t("verifyAgain")} variant="outline" />
        </section>
      )}
      {checklist ? (
        <ChecklistTile done={checklist} />
      ) : (
        !started && <HeroTile done={{ machine: machines.length > 0, storage: backups.targets > 0, server: false }} />
      )}
      {(started || machines.length > 0) && (
        <>
          {started && <ServersShelf servers={servers} total={total} />}
          <div className="grid grid-cols-2 gap-4 @4xl:grid-cols-4">
            <MetricTile label={t("metrics.online")} icon={Boxes} value={String(online)} detail={t("metrics.ofServers", { count: total })} />
            <MetricTile label={t("metrics.players")} icon={Users} value={String(players)} detail={t("metrics.playersNow")} />
            <MetricTile label={t("metrics.machines")} icon={Cpu} value={String(connected)} detail={t("metrics.ofMachines", { count: machines.length })} />
            <MetricTile
              label={t("metrics.spent")}
              icon={Coins}
              value={spending ? formatUsd(spending.lastMonth, locale) : undefined}
              detail={
                !spending
                  ? t("metrics.noClouds")
                  : spending.left == null
                    ? t("metrics.month")
                    : t("metrics.left", { left: formatUsd(spending.left, locale) })
              }
            />
          </div>
          <div className="grid items-start gap-4 @3xl:grid-cols-2">
            <MachinesTile machines={machines} />
            <BentoTile title={t("backups.title")} icon={HardDrive} action={{ href: "/storage", label: t("backups.action") }}>
              {backups.targets === 0 ? (
                <TileEmpty>{t("backups.empty")}</TileEmpty>
              ) : (
                <div className="grid gap-1">
                  <p className="text-sm font-medium">{t("backups.protected", { count: backups.protected })}</p>
                  <p className="text-sm text-muted-foreground">
                    {backups.unprotected > 0 ? t("backups.unprotected", { count: backups.unprotected }) : t("backups.all")}
                  </p>
                </div>
              )}
            </BentoTile>
          </div>
        </>
      )}
    </Page>
  );
}
