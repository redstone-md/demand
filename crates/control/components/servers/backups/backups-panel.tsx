import type { BackupSettingsView, ServerView, SnapshotView, TargetView } from "@volt/api";
import { DatabaseBackup, HardDrive, KeyRound, RefreshCw, Settings2, ShieldCheck } from "lucide-react";
import { useState } from "react";
import { useLocale, useTranslations } from "use-intl";
import Link from "volt-rs/link";
import { useRouter } from "volt-rs/navigation";

import { TileEmpty } from "@/components/app/bento-tile";
import { SettingCard, SettingGrid } from "@/components/app/setting-card";
import { Pane, SettingsPanes } from "@/components/app/settings-panes";
import { formatMoment } from "@/components/machines/format";
import { runLabel } from "@/components/servers/run-badge";
import { BackupSettings } from "@/components/servers/backups/backup-settings";
import { CheckStatus } from "@/components/servers/backups/check-status";
import { JobStatus } from "@/components/servers/backups/job-status";
import { PasswordReveal } from "@/components/servers/backups/password-reveal";
import { SnapshotTable } from "@/components/servers/backups/snapshot-table";
import { useBackups } from "@/components/servers/backups/use-backups";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { RecoveryKitLink } from "@/components/storage/recovery-kit-link";
import { SpaceBar } from "@/components/storage/space-bar";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Skeleton } from "@/components/ui/skeleton";
import { useServerText } from "@/lib/i18n/server-text";

interface BackupsPanelProps {
  server: ServerView;
  settings: BackupSettingsView;
  targets: TargetView[];
  maxKeep: number;
  crashOutdated: boolean;
  checkOutdated: boolean;
}

/** The Backups tab: snapshots with back up and restore, the latest job's progress, and the settings. */
export function BackupsPanel({ server, settings, targets, maxKeep, crashOutdated, checkOutdated }: BackupsPanelProps) {
  const t = useTranslations("storage.backups");
  const common = useTranslations("storage");
  const locale = useLocale();
  const router = useRouter();
  const configured = settings.targetId !== "";
  const backups = useBackups(server.id, configured, () => router.refresh());
  const [restoring, setRestoring] = useState<SnapshotView | null>(null);
  const [pending, setPending] = useState(false);
  const serverText = useServerText();
  const [actionError, setActionError] = useState<string>();
  const phase = runLabel(server);
  const stopped = phase === "offline" || phase === "failed";
  const idle = stopped && !backups.running;
  const inUse = targets.find((target) => target.id === settings.targetId);
  const latestJob = backups.jobs.at(-1);
  const { all: checks, broken } = backups.checks;
  // The alert already says how a failed check ended.
  const told = broken && latestJob?.kind === "check" && latestJob.state === "failed";

  const act = async (work: () => Promise<void>) => {
    setPending(true);
    setActionError(undefined);
    try {
      await work();
      setRestoring(null);
    } catch (failure) {
      setActionError(failure instanceof Error ? failure.message : String(failure));
    } finally {
      setPending(false);
    }
  };

  const list = () => {
    if (backups.snapshots === undefined) {
      return (
        <div className="grid gap-2" aria-busy="true">
          {[0, 1, 2].map((row) => (
            <Skeleton key={row} className="h-10 w-full" />
          ))}
        </div>
      );
    }
    if (backups.snapshots === null) return <TileEmpty>{t("unknown")}</TileEmpty>;
    if (backups.snapshots.length === 0) return <TileEmpty>{t("empty")}</TileEmpty>;
    return <SnapshotTable snapshots={backups.snapshots} checks={checks} canRestore={idle} onRestore={setRestoring} />;
  };

  const panes = [
    { id: "snapshots", label: t("snapshots"), icon: DatabaseBackup },
    { id: "settings", label: t("settings.title"), icon: Settings2, also: ["recovery"] },
  ];
  return (
    <>
      <SettingsPanes bare label={t("title")} name={`backups:${server.id}`} panes={panes}>
        {(open, onOpen) => (
          <>
            <Pane bare open={open === "snapshots"}>
              {!configured && (
                <Empty className="border border-dashed">
                  <EmptyHeader>
                    <EmptyMedia variant="icon">
                      <DatabaseBackup />
                    </EmptyMedia>
                    <EmptyTitle>{t("noTargetTitle")}</EmptyTitle>
                    <EmptyDescription>{t("noTarget")}</EmptyDescription>
                  </EmptyHeader>
                  <EmptyContent>
                    <Button onClick={() => onOpen("settings")}>
                      <HardDrive /> {t("choose")}
                    </Button>
                  </EmptyContent>
                </Empty>
              )}
              <div hidden={!configured} className="@container grid gap-4 rounded-2xl border bg-card p-5 [&[hidden]]:hidden">
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <p className="text-sm text-muted-foreground">
                    {backups.snapshots ? t("count", { count: backups.snapshots.length }) : t("lead")}
                  </p>
                  {configured && (
                    <div className="flex flex-wrap gap-2">
                      <Button size="sm" variant="outline" onClick={() => void backups.refresh()} disabled={backups.loading}>
                        <RefreshCw className={backups.loading ? "animate-spin motion-reduce:animate-none" : undefined} />
                        {t("refresh")}
                      </Button>
                      <Button
                        size="sm"
                        variant="outline"
                        onClick={() => void act(backups.check)}
                        disabled={!idle || pending || checkOutdated || !backups.snapshots?.length}
                      >
                        <ShieldCheck /> {t("check.now")}
                      </Button>
                      <Button size="sm" onClick={() => void act(backups.backUp)} disabled={!idle || pending}>
                        <DatabaseBackup /> {t("backUp")}
                      </Button>
                    </div>
                  )}
                </div>
                {inUse?.space?.nearlyFull && <SpaceBar space={inUse.space} kind={inUse.kind} />}
                {configured && !stopped && <p className="text-xs text-muted-foreground">{t("needsStop")}</p>}
                {configured && checkOutdated && <p className="text-xs text-muted-foreground">{t("check.outdated")}</p>}
                {configured && (
                  <CheckStatus
                    snapshots={backups.snapshots}
                    checks={checks}
                    broken={broken}
                    canBackUp={idle && !pending}
                    onBackUp={() => void act(backups.backUp)}
                  />
                )}
                {latestJob && !told && <JobStatus job={latestJob} />}
                {(backups.error || (actionError && !restoring)) && (
                  <p className="text-sm text-danger">{serverText(actionError ?? backups.error ?? "")}</p>
                )}
                {list()}
              </div>
            </Pane>
            <Pane bare open={open === "settings"}>
              <SettingGrid>
                {targets.length === 0 ? (
                  <SettingCard
                    title={t("settings.title")}
                    description={t("noStorage")}
                    icon={Settings2}
                    action={
                      <Button asChild size="sm">
                        <Link href="/storage">
                          <HardDrive /> {t("addStorage")}
                        </Link>
                      </Button>
                    }
                  />
                ) : (
                  <BackupSettings serverId={server.id} settings={settings} targets={targets} maxKeep={maxKeep} crashOutdated={crashOutdated} />
                )}
                {configured && (
                  <SettingCard title={t("recovery")} description={t("password.text")} icon={KeyRound}>
                    <PasswordReveal serverId={server.id} />
                    <RecoveryKitLink href={`/api/servers/${encodeURIComponent(server.id)}/recovery-kit`} id={`server-${server.id}`} />
                  </SettingCard>
                )}
              </SettingGrid>
            </Pane>
          </>
        )}
      </SettingsPanes>
      <ConfirmDialog
        open={restoring !== null}
        title={t("restoreTitle", { time: restoring ? formatMoment(restoring.time, locale) : "" })}
        text={t("restoreText")}
        confirm={pending ? t("restoring") : t("restoreConfirm")}
        cancel={common("cancel")}
        pending={pending}
        error={actionError && serverText(actionError)}
        destructive
        onClose={() => setRestoring(null)}
        onConfirm={() => restoring && void act(() => backups.restore(restoring.id))}
      />
    </>
  );
}
