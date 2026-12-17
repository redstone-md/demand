import { removeMachine, type PageProps } from "@volt/api";
import { Activity, ArrowLeft, Cpu, Info, Trash2, TriangleAlert } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { PageHeader } from "@/components/app/page-header";
import { ValueGrid } from "@/components/app/value-grid";
import { FormSection } from "@/components/forms/form-section";
import { formatBytes, formatMoment } from "@/components/machines/format";
import { MachineStatus } from "@/components/machines/status-badge";
import { UsageMeter } from "@/components/machines/usage-meter";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Machine" };

/** One machine: live usage while connected, what its agent reported, and removal. */
export default function MachinePage({ data }: PageProps<"/machines/[id]">) {
  const t = useTranslations("machines.detail");
  const machines = useTranslations("machines");
  const locale = useLocale();
  const { machine } = data;
  const { facts } = machine;
  const connected = facts.agentVersion !== "";
  const used = (usedText: string, total: string) => t("used", { used: usedText, total });
  const seen = machine.online
    ? machines("onlineSince", { time: formatMoment(machine.onlineSince ?? 0, locale) })
    : machine.lastSeenAt
      ? machines("lastSeen", { time: formatMoment(machine.lastSeenAt, locale) })
      : machines("neverConnected");
  return (
    <div className="flex w-full max-w-6xl flex-col gap-6">
      <PageHeader
        title={machine.name}
        description={connected ? `${facts.hostname} · ${facts.os}` : machines("waiting")}
        actions={
          <div className="flex flex-wrap items-center gap-2">
            <MachineStatus online={machine.online} />
            <Button asChild variant="outline">
              <Link href="/machines">
                <ArrowLeft /> {t("back")}
              </Link>
            </Button>
          </div>
        }
      />
      <div className="grid items-start gap-3.5 lg:grid-cols-3">
        <BentoTile title={t("status")} icon={Activity} className="lg:col-span-2">
          <p className="text-sm text-muted-foreground">{seen}</p>
          {machine.online ? (
            <div className="grid gap-4 sm:grid-cols-2">
              <UsageMeter
                label={t("memory")}
                total={facts.memoryBytes}
                available={machine.memoryAvailableBytes}
                empty={t("noReport")}
                usedLabel={used}
              />
              <UsageMeter
                label={t("disk")}
                total={facts.diskBytes}
                available={machine.diskAvailableBytes}
                empty={t("noReport")}
                usedLabel={used}
              />
              <div className="flex items-baseline justify-between gap-3 text-sm sm:col-span-2">
                <span className="text-muted-foreground">{t("load")}</span>
                <span className="font-medium tabular-nums">
                  {machine.load == null ? t("noReport") : `${Math.round(machine.load * 100)}%`}
                </span>
              </div>
            </div>
          ) : (
            <TileEmpty>{connected ? t("offlineText") : t("waitingText")}</TileEmpty>
          )}
        </BentoTile>
        <BentoTile title={t("hardware")} icon={Cpu}>
          {connected ? (
            <ValueGrid
              className="sm:grid-cols-1"
              values={[
                { id: "cpus", label: t("cpus"), value: String(facts.cpus) },
                { id: "memory", label: t("memory"), value: formatBytes(facts.memoryBytes) },
                { id: "disk", label: t("disk"), value: formatBytes(facts.diskBytes) },
                { id: "arch", label: t("arch"), value: facts.arch },
              ]}
            />
          ) : (
            <TileEmpty>{t("noFacts")}</TileEmpty>
          )}
        </BentoTile>
        <BentoTile title={t("system")} icon={Info} className="lg:col-span-3">
          <ValueGrid
            className="lg:grid-cols-3"
            values={[
              { id: "hostname", label: t("hostname"), value: facts.hostname },
              { id: "os", label: t("os"), value: facts.os },
              { id: "kernel", label: t("kernel"), value: facts.kernel },
              { id: "runtime", label: t("runtime"), value: connected ? machines(`runtime.${facts.runtime}`) : "" },
              { id: "agent", label: t("agent"), value: facts.agentVersion },
              { id: "enrolled", label: t("enrolled"), value: formatMoment(machine.enrolledAt, locale) },
            ]}
          />
        </BentoTile>
      </div>
      <div className="rounded-2xl border border-destructive/40 bg-card p-5 sm:p-6">
        <FormSection title={t("dangerTitle")} description={t("dangerText")} icon={TriangleAlert}>
          <Form action={removeMachine} className="flex flex-wrap items-center justify-between gap-4">
            <input type="hidden" name="id" value={machine.id} />
            <p className="max-w-md text-sm text-muted-foreground">{t("removeText", { name: machine.name })}</p>
            <Button type="submit" variant="outline" className="text-danger hover:bg-destructive/15 hover:text-foreground">
              <Trash2 /> {t("remove")}
            </Button>
          </Form>
        </FormSection>
      </div>
    </div>
  );
}
