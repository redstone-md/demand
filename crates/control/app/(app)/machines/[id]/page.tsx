import { removeMachine, type PageProps } from "@volt/api";
import { ArrowLeft, Bot, ChartLine, Clock, Cloud, Cpu, DoorOpen, HardDrive, Info, ListTree, MemoryStick, PlugZap, Shuffle, Trash2, TriangleAlert } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { BentoTile } from "@/components/app/bento-tile";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { DetailList } from "@/components/app/detail-list";
import { InstanceActions } from "@/components/clouds/instance-actions";
import { InstanceBadge } from "@/components/clouds/instance-badge";
import { InstanceDetails } from "@/components/clouds/instance-details";
import { ReclaimedNotice } from "@/components/clouds/reclaimed-notice";
import { FormSection } from "@/components/forms/form-section";
import { EntranceForm } from "@/components/machines/entrance-form";
import { formatBytes, formatDuration, formatMoment, formatShare } from "@/components/machines/format";
import { HistorySection } from "@/components/machines/history-section";
import { MetricTile } from "@/components/machines/metric-tile";
import { OsIcon } from "@/components/machines/os-icon";
import { PlacementForm } from "@/components/machines/placement-form";
import { ProcessList } from "@/components/machines/process-list";
import { EntranceBadge } from "@/components/machines/entrance-badge";
import { BridgeBadge } from "@/components/machines/bridge-badge";
import { MachineStatus } from "@/components/machines/status-badge";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { RoomTile } from "@/components/room/room-tile";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Machine" };

/** Used part of a resource, or nothing before the first heartbeat. */
function usage(total: number, available?: number | null) {
  if (available == null || total <= 0) return undefined;
  const used = Math.max(0, total - available);
  return { used, percent: (used / total) * 100 };
}

/** One machine: live figures while connected, what its agent reported, and removal. */
export default function MachinePage({ data }: PageProps<"/machines/[id]">) {
  const t = useTranslations("machines.detail");
  const machines = useTranslations("machines");
  const clouds = useTranslations("clouds");
  const locale = useLocale();
  useAutoRefresh(HEARTBEAT_SECONDS);
  const { machine } = data;
  const { facts } = machine;
  const connected = facts.agentVersion !== "";
  const memory = usage(facts.memoryBytes, machine.memoryAvailableBytes);
  const disk = usage(facts.diskBytes, machine.diskAvailableBytes);
  const seen = machine.online
    ? machines("onlineSince", { time: formatMoment(machine.onlineSince ?? 0, locale) })
    : machine.lastSeenAt
      ? machines("lastSeen", { time: formatMoment(machine.lastSeenAt, locale) })
      : machines("neverConnected");
  const panes = [
    { id: "load", label: t("load"), icon: ChartLine },
    { id: "processes", label: t("processes"), icon: ListTree },
    { id: "system", label: t("system"), icon: Info },
    ...(machine.entrance ? [{ id: "entrance", label: machines("entrance.title"), icon: DoorOpen }] : []),
    data.cloud ? { id: "cloud", label: clouds("tile.title"), icon: Cloud } : { id: "placement", label: machines("placement.title"), icon: Shuffle },
    { id: "danger", label: t("dangerTitle"), icon: TriangleAlert, danger: true },
  ];
  return (
    <Page fill>
      <section className="flex flex-wrap items-center gap-4 rounded-2xl border bg-card p-5 @xl:p-6">
        <OsIcon distribution={facts.distribution} os={facts.os} size="lg" />
        <div className="min-w-0 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="truncate text-2xl font-semibold tracking-tight">{machine.name}</h1>
            <MachineStatus online={machine.online} />
            {machine.entrance?.open ? (
              <EntranceBadge />
            ) : (
              <BridgeBadge count={machine.bridgeFor} traffic={machine.bridgeTraffic} />
            )}
          </div>
          <p className="truncate text-sm text-muted-foreground">
            {connected ? [facts.hostname, facts.os, facts.arch].filter(Boolean).join(" · ") : machines("waiting")}
          </p>
        </div>
        <Button asChild variant="outline" className="@max-xl:size-9 @max-xl:px-0">
          <Link href="/machines">
            <ArrowLeft /> <span className="@max-xl:sr-only">{t("back")}</span>
          </Link>
        </Button>
      </section>

      {!machine.online && (
        <p className="flex items-center gap-2 rounded-2xl border border-dashed px-5 py-3 text-sm text-muted-foreground">
          <PlugZap className="size-4 shrink-0" aria-hidden="true" />
          {connected ? t("offlineText") : t("waitingText")}
        </p>
      )}

      <SettingsPanes bare label={machine.name} name={`machine:${machine.id}`} panes={panes}>
        {(open) => (
          <>
            <Pane bare open={open === "load"}>
              <div className="grid gap-3.5">
                <div className="grid grid-cols-2 gap-3.5 @3xl:grid-cols-4">
                  <MetricTile
                    label={t("cpu")}
                    icon={Cpu}
                    value={machine.cpu == null ? undefined : formatShare(machine.cpu)}
                    detail={connected ? t("cores", { count: facts.cpus }) : undefined}
                    percent={(machine.cpu ?? 0) * 100}
                  />
                  <MetricTile
                    label={t("memory")}
                    icon={MemoryStick}
                    value={memory && formatBytes(memory.used)}
                    detail={connected ? t("of", { total: formatBytes(facts.memoryBytes) }) : undefined}
                    percent={memory?.percent ?? 0}
                  />
                  <MetricTile
                    label={t("disk")}
                    icon={HardDrive}
                    value={disk && formatBytes(disk.used)}
                    detail={connected ? t("of", { total: formatBytes(facts.diskBytes) }) : undefined}
                    percent={disk?.percent ?? 0}
                  />
                  <MetricTile
                    label={t("uptime")}
                    icon={Clock}
                    value={machine.uptimeSeconds == null ? undefined : formatDuration(machine.uptimeSeconds, locale)}
                    detail={facts.bootTime > 0 ? t("booted", { time: formatMoment(facts.bootTime, locale) }) : undefined}
                  />
                </div>
                {machine.room && <RoomTile room={machine.room} />}
                <HistorySection machineId={machine.id} facts={facts} range={data.range} points={data.history} />
              </div>
            </Pane>
            <Pane bare open={open === "processes"}>
              <ProcessList processes={machine.processes} />
            </Pane>
            <Pane bare open={open === "system"}>
              <div className="grid gap-3.5 @4xl:grid-cols-2">
                <BentoTile title={t("system")} icon={Info}>
                  <DetailList
                    details={[
                      { id: "hostname", label: t("hostname"), value: facts.hostname },
                      {
                        id: "os",
                        label: t("os"),
                        value: facts.os && (
                          <>
                            <OsIcon distribution={facts.distribution} os={facts.os} className="size-6 rounded-md border-0 bg-transparent [&>*]:size-4" />
                            <span>{facts.os}</span>
                          </>
                        ),
                      },
                      { id: "kernel", label: t("kernel"), value: facts.kernel && <span className="font-mono break-all">{facts.kernel}</span> },
                      { id: "arch", label: t("arch"), value: facts.arch && <span className="font-mono">{facts.arch}</span> },
                    ]}
                  />
                </BentoTile>
                <BentoTile title={t("agentTile")} icon={Bot}>
                  <DetailList
                    details={[
                      { id: "connection", label: t("connection"), value: seen },
                      { id: "agent", label: t("agent"), value: facts.agentVersion && <span className="font-mono">{facts.agentVersion}</span> },
                      { id: "runtime", label: t("runtime"), value: connected ? machines(`runtime.${facts.runtime}`) : "" },
                      { id: "enrolled", label: t("enrolled"), value: formatMoment(machine.enrolledAt, locale) },
                    ]}
                  />
                </BentoTile>
              </div>
            </Pane>
            {data.cloud ? (
              <Pane bare open={open === "cloud"}>
                <BentoTile title={clouds("tile.title")} icon={Cloud}>
                  <div className="flex flex-wrap items-center justify-between gap-3">
                    <InstanceBadge state={data.cloud.state} />
                    <InstanceActions machine={data.cloud} />
                  </div>
                  <ReclaimedNotice at={data.cloud.interruptedAt} place="machine" />
                  {/* An older agent cannot save the servers in time; the machine works otherwise. */}
                  {data.cloud.market === "spot" && connected && !facts.watchesPreemption && (
                    <p className="text-sm text-danger">{clouds("reclaimed.oldAgent")}</p>
                  )}
                  <InstanceDetails machine={data.cloud} withAccount />
                </BentoTile>
              </Pane>
            ) : (
              <Pane bare open={open === "placement"}>
                <div className="rounded-2xl border bg-card p-5 @xl:p-6">
                  <PlacementForm machine={machine} />
                </div>
              </Pane>
            )}
            {machine.entrance && (
              <Pane bare open={open === "entrance"}>
                <div className="rounded-2xl border bg-card p-5 @xl:p-6">
                  <EntranceForm machine={machine} entrance={machine.entrance} />
                </div>
              </Pane>
            )}
            <Pane bare open={open === "danger"}>
              <div className="rounded-2xl border border-destructive/40 bg-card p-5 @xl:p-6">
                <FormSection stacked title={t("dangerTitle")} description={t("dangerText")} icon={TriangleAlert}>
                  <Form action={removeMachine} className="flex flex-wrap items-center justify-between gap-4">
                    <input type="hidden" name="id" value={machine.id} />
                    <p className="max-w-md text-sm text-muted-foreground">{t("removeText", { name: machine.name })}</p>
                    <Button type="submit" variant="outline" className="text-danger hover:bg-destructive/15 hover:text-foreground">
                      <Trash2 /> {t("remove")}
                    </Button>
                  </Form>
                </FormSection>
              </div>
            </Pane>
          </>
        )}
      </SettingsPanes>
    </Page>
  );
}
