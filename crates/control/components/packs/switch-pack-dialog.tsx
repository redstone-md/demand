import { changeServerPack, planPack, powerServer, readPack, type PackCard, type PackChange, type PackSource, type PackVersion, type ServerDetailPage } from "@volt/api";
import { TriangleAlert } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { PackPlan } from "@/components/packs/pack-plan";
import { useLoaded } from "@/components/packs/use-loaded";
import { usePackVersions } from "@/components/packs/use-pack-versions";
import { formatMemory } from "@/components/servers/memory";
import { isTransitional, runLabel } from "@/components/servers/run-badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** A pack chosen for the server; the newest version when none is named. */
export interface PickedPack {
  source: PackSource;
  project: string;
  card?: PackCard;
  version?: PackVersion;
}

interface SwitchPackDialogProps {
  detail: ServerDetailPage;
  picked: PickedPack | null;
  onClose: () => void;
}

/** The last step before a server gets another pack: what it brings, and what happens to the world and files. */
export function SwitchPackDialog({ detail, picked, onClose }: SwitchPackDialogProps) {
  return (
    <Dialog open={picked !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex max-h-[88dvh] flex-col sm:max-w-3xl">
        {picked && <SwitchPack key={`${picked.source}:${picked.project}`} detail={detail} picked={picked} onClose={onClose} />}
      </DialogContent>
    </Dialog>
  );
}

const STOPPED = new Set(["offline", "failed", "noMachine", "machineOffline"]);

function SwitchPack({ detail, picked, onClose }: SwitchPackDialogProps & { picked: PickedPack }) {
  const t = useTranslations("packs");
  const common = useTranslations("common");
  const router = useRouter();
  const text = useServerText();
  const actionMessage = useActionMessage();
  const { server, pack } = detail;
  const { source, project } = picked;
  const list = usePackVersions(source, project);
  const version = picked.version ?? list.versions?.[0];
  const read = useLoaded(picked.card ? undefined : `${source}:${project}`, () => readPack({ source, project }));
  const card = picked.card ?? read.value?.card;
  const plan = useLoaded(version && `${source}:${project}:${version.id}`, () => planPack({ source, project, version: version!.id }));

  const same = pack?.source === source && pack.project === project;
  const canSnapshot = detail.onDemand.hasBackupTarget && server.capabilities.includes("server.backups");
  const files = server.capabilities.includes("server.files");
  const [snapshot, setSnapshot] = useState(canSnapshot);
  const [newWorld, setNewWorld] = useState(files && !same);
  const [clean, setClean] = useState(files && !same);
  const [memory, setMemory] = useState(true);
  const [busy, setBusy] = useState<"stop" | "install" | "start">();
  const [error, setError] = useState<string>();
  const [done, setDone] = useState<PackChange>();

  const label = runLabel(server);
  const stopped = STOPPED.has(label);
  const needsStop = !stopped && (snapshot || newWorld || clean);
  const suggested = plan.value?.memoryMb ?? 0;
  const short = suggested > server.memoryMb;
  const ready = version && plan.value && plan.value.blocked.length === 0;
  // The server may stop, or refuse to, while the dialog stays open.
  useEffect(() => setError(undefined), [label]);

  const run = async (step: "stop" | "install" | "start", work: () => Promise<unknown>) => {
    setBusy(step);
    setError(undefined);
    try {
      await work();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setBusy(undefined);
    }
  };
  const stop = () =>
    run("stop", async () => {
      await powerServer({ id: server.id, action: "stop" });
      router.refresh();
    });
  const install = () =>
    run("install", async () => {
      const change = await changeServerPack({ id: server.id, source, project, version: version!.id, snapshot, newWorld, clean, memory: memory && short });
      setDone(change);
      router.refresh();
    });
  const start = () =>
    run("start", async () => {
      await powerServer({ id: server.id, action: "start" });
      onClose();
      void router.push(`/servers/${server.id}/console`);
    });

  return (
    <>
      <DialogHeader>
        <DialogTitle>{card?.title ?? t("loading")}</DialogTitle>
        <DialogDescription>{version ? t("switch.text", { version: version.name }) : t("new.checking")}</DialogDescription>
      </DialogHeader>
      {done ? (
        <p role="status" className="py-4 text-sm">
          {done.pending ? text(done.message) : t("switch.done", { name: card?.title ?? "" })}
        </p>
      ) : (
        <div className="@container -mx-6 min-h-0 flex-1 overflow-y-auto px-6">
          <div className="grid items-start gap-5 @2xl:grid-cols-[minmax(0,17rem)_minmax(0,1fr)]">
            <PackPlan card={card} version={version?.name} plan={plan.value} error={plan.error ?? list.error ?? read.error} />
            <div className="grid gap-4 text-sm">
              {needsStop && (
                <div role="status" className="flex flex-wrap items-center gap-3 rounded-xl border px-4 py-3">
                  <TriangleAlert className="size-4 shrink-0 text-chart-4" aria-hidden="true" />
                  <p className="min-w-0 flex-1 basis-44">{t("switch.running")}</p>
                  <Button size="sm" variant="outline" disabled={busy !== undefined || isTransitional(label)} onClick={() => void stop()}>
                    {(busy === "stop" || label === "stopping") && <CubeSpinner />}
                    {label === "stopping" ? t("switch.stopping") : t("switch.stop")}
                  </Button>
                </div>
              )}
              {files && <Choice label={t("switch.world")} text={t("switch.worldText")} checked={newWorld} onChange={setNewWorld} disabled={busy !== undefined} />}
              {!newWorld && !same && (
                <p className="flex items-start gap-2 text-chart-4">
                  <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" /> {t("switch.oldWorld")}
                </p>
              )}
              {files && <Choice label={t("switch.clean")} text={t("switch.cleanText")} checked={clean} onChange={setClean} disabled={busy !== undefined} />}
              {short && (
                <Choice
                  label={t("switch.memory", { memory: formatMemory(suggested) })}
                  text={t("switch.memoryText", { now: formatMemory(server.memoryMb) })}
                  checked={memory}
                  onChange={setMemory}
                  disabled={busy !== undefined}
                />
              )}
              {canSnapshot ? (
                <Choice label={t("installed.snapshot")} checked={snapshot} onChange={setSnapshot} disabled={busy !== undefined} />
              ) : (
                !(newWorld && clean) && <p className="text-muted-foreground">{t("installed.noSnapshot")}</p>
              )}
            </div>
          </div>
        </div>
      )}
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
      <DialogFooter>
        <Button variant="outline" onClick={onClose}>
          {done ? common("close") : common("cancel")}
        </Button>
        {!done && (
          <Button disabled={!ready || needsStop || busy !== undefined} onClick={() => void install()}>
            {busy === "install" && <CubeSpinner />}
            {busy === "install" ? t(snapshot ? "installed.snapping" : "switch.installing") : t("switch.install")}
          </Button>
        )}
        {done && !done.pending && stopped && server.capabilities.includes("server.power") && (
          <Button disabled={busy !== undefined} onClick={() => void start()}>
            {busy === "start" && <CubeSpinner />} {t("switch.start")}
          </Button>
        )}
      </DialogFooter>
    </>
  );
}

interface ChoiceProps {
  label: string;
  text?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled: boolean;
}

function Choice({ label, text, checked, onChange, disabled }: ChoiceProps) {
  const id = useId();
  return (
    <div className="flex items-start gap-3">
      <Switch id={id} checked={checked} onCheckedChange={onChange} disabled={disabled} className="mt-0.5" />
      <Label htmlFor={id} className="grid gap-1 leading-snug">
        {label}
        {text && <span className="text-xs font-normal text-muted-foreground">{text}</span>}
      </Label>
    </div>
  );
}
