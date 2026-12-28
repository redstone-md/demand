import type { SaveJob, ServerView } from "@volt/api";
import { Earth, Map as MapIcon, Plus, RefreshCw, Upload, UploadCloud } from "lucide-react";
import { Activity, useCallback, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { useUnsaved } from "@/components/servers/frame/unsaved";
import { Toasts, useNotify } from "@/components/servers/plugins/toasts";
import { runLabel } from "@/components/servers/run-badge";
import { CreateDialog } from "@/components/servers/saves/create-dialog";
import { FolderPicker } from "@/components/servers/saves/folder-picker";
import { ImportDialog } from "@/components/servers/saves/import-dialog";
import { MapsPanel } from "@/components/servers/saves/maps/maps-panel";
import type { PlayState } from "@/components/servers/saves/play-now";
import { SaveDialogs } from "@/components/servers/saves/save-dialogs";
import { SaveJobStrip } from "@/components/servers/saves/save-job";
import { SaveShelf } from "@/components/servers/saves/save-shelf";
import { SavesUnavailable } from "@/components/servers/saves/saves-unavailable";
import { useSaveActions } from "@/components/servers/saves/use-save-actions";
import { useServerUpload } from "@/components/servers/files/use-server-upload";
import { useSaves } from "@/components/servers/saves/use-saves";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useFileDrop } from "@/lib/gestures/use-file-drop";
import { useServerText } from "@/lib/i18n/server-text";

interface SavesPanelProps {
  server: ServerView;
  maxPart: number;
}

/** The Saves tab: the save in play, the stored ones, and for Minecraft the map catalogue. */
export function SavesPanel(props: SavesPanelProps) {
  return (
    <Toasts>
      <Panel {...props} />
    </Toasts>
  );
}

function Panel({ server, maxPart }: SavesPanelProps) {
  const t = useTranslations("saves");
  const notify = useNotify();
  const serverText = useServerText();
  const router = useRouter();
  const [view, setView] = useState("saves");
  const [mapsOpened, setMapsOpened] = useState(false);
  const [dialog, setDialog] = useState<"create" | "import" | "folders" | null>(null);
  const [dropped, setDropped] = useState<File | null>(null);
  const [dismissed, setDismissed] = useState("");

  const label = runLabel(server);
  const unreachable = label === "noMachine" || label === "machineOffline";
  const state: PlayState = {
    running: !unreachable && label !== "offline" && label !== "failed",
    power: server.capabilities.includes("server.power"),
    players: server.players?.online ?? 0,
  };

  const onEnded = useCallback(
    (job: SaveJob) => {
      // The server may have stopped, started or got other settings.
      router.refresh();
      if (job.state !== "done") return;
      const description = job.message ? t("jobs.notStarted", { message: serverText(job.message) }) : undefined;
      notify({ title: t(`jobs.${job.kind}Done`, { name: job.name || t("facts.unnamed") }), description, duration: job.message ? 12_000 : undefined });
    },
    [notify, router, serverText, t],
  );
  const { list, loading, error, job, running: changing, refresh, track } = useSaves(server.id, unreachable ? null : label, onEnded);
  const actions = useSaveActions(server.id, state, track, refresh);
  const upload = useServerUpload(server.id, maxPart);
  useUnsaved(upload.sent !== null);

  const rules = list?.rules;
  const ready = rules !== undefined && rules.paths.length > 0;
  const openImport = (file: File | null) => {
    setDropped(file);
    setDialog("import");
  };
  const files = useFileDrop(([file]) => ready && rules.import && !changing && file && openImport(file));

  if (unreachable || (!list && error) || list?.started === false) {
    return <SavesUnavailable label={label} unstarted={list?.started === false} error={error} loading={loading} onRetry={refresh} />;
  }
  const shown = job && job.state !== "done" && job.id !== dismissed ? job : null;
  const maps = rules?.minecraft === true;
  return (
    <section aria-label={t("views.saves")} className="relative flex min-h-0 flex-1 flex-col gap-3.5" {...files.drop}>
      <div className="flex shrink-0 flex-wrap items-center justify-between gap-2.5">
        {maps ? (
          <Tabs
            value={view}
            onValueChange={(next) => {
              setView(next);
              if (next === "maps") setMapsOpened(true);
            }}
          >
            <TabsList aria-label={t("views.label")}>
              <TabsTrigger value="saves" className="px-3">
                <Earth /> {t("views.saves")}
              </TabsTrigger>
              <TabsTrigger value="maps" className="px-3">
                <MapIcon /> {t("views.maps")}
              </TabsTrigger>
            </TabsList>
          </Tabs>
        ) : (
          <p className="min-w-0 max-w-2xl text-sm text-muted-foreground">{t("lead")}</p>
        )}
        {ready && (
          <div className="flex flex-wrap gap-2">
            <Button size="icon" variant="ghost" className="size-8" onClick={() => void refresh()} disabled={loading} aria-label={t("actions.refresh")}>
              <RefreshCw className={loading ? "animate-spin motion-reduce:animate-none" : undefined} />
            </Button>
            {rules.import && (
              <Button size="sm" variant="outline" disabled={changing} onClick={() => openImport(null)}>
                <Upload /> {t("actions.import")}
              </Button>
            )}
            {rules.fresh && (
              <Button size="sm" disabled={changing} onClick={() => setDialog("create")}>
                <Plus /> {t("actions.create")}
              </Button>
            )}
          </div>
        )}
      </div>
      {shown && <SaveJobStrip job={shown} onDismiss={() => setDismissed(shown.id)} />}
      {error && list && (
        <p role="alert" className="shrink-0 text-sm text-danger">
          {error}
        </p>
      )}
      {rules && !ready ? (
        <div className="mx-auto grid w-full max-w-2xl min-w-0 gap-4 rounded-2xl border bg-card p-5">
          <div className="grid gap-1">
            <h2 className="font-semibold">{t("folders.title")}</h2>
            <p className="text-sm text-muted-foreground">{t("folders.text")}</p>
          </div>
          <FolderPicker serverId={server.id} initial={[]} onChosen={() => void refresh()} />
        </div>
      ) : (
        <>
          <Activity mode={view === "saves" ? "visible" : "hidden"}>
            <SaveShelf
              server={server}
              list={list}
              live={label === "online"}
              running={state.running}
              busy={changing}
              onAction={actions.ask}
              onFolders={rules && !rules.known && list.saves.length < 2 ? () => setDialog("folders") : undefined}
            />
          </Activity>
          {/* Its search and pages stay while the reader looks at the saves. */}
          {maps && mapsOpened && (
            <Activity mode={view === "maps" ? "visible" : "hidden"}>
              <MapsPanel server={server} state={state} job={changing ? job : null} saves={list?.saves ?? []} onStarted={track} onImport={() => openImport(null)} />
            </Activity>
          )}
        </>
      )}
      {files.dragging && ready && rules.import && (
        <div className="pointer-events-none absolute inset-0 z-20 flex flex-col items-center justify-center gap-2 rounded-2xl border-2 border-dashed border-primary bg-background/90 text-center">
          <UploadCloud className="size-10 text-primary" aria-hidden="true" />
          <p className="text-lg font-medium">{t("import.dropTitle")}</p>
          <p className="text-sm text-muted-foreground">{t("import.dropText", { server: server.name })}</p>
        </div>
      )}
      {rules && (
        <>
          <CreateDialog
            serverId={server.id}
            rules={rules}
            state={state}
            open={dialog === "create"}
            onClose={() => setDialog(null)}
            onCreated={(save, name, play) => {
              if (play) void actions.play(save);
              else notify({ title: t("jobs.created", { name }) });
              void refresh();
            }}
          />
          <ImportDialog serverId={server.id} rules={rules} state={state} upload={upload} open={dialog === "import"} dropped={dropped} onClose={() => setDialog(null)} onStarted={track} />
          <Dialog open={dialog === "folders"} onOpenChange={(open) => !open && setDialog(null)}>
            <DialogContent className="sm:max-w-xl">
              <DialogHeader>
                <DialogTitle>{t("folders.title")}</DialogTitle>
                <DialogDescription>{t("folders.text")}</DialogDescription>
              </DialogHeader>
              <FolderPicker
                serverId={server.id}
                initial={rules.paths}
                onChosen={() => {
                  setDialog(null);
                  void refresh();
                }}
              />
            </DialogContent>
          </Dialog>
        </>
      )}
      <SaveDialogs actions={actions} state={state} active={list?.saves[0]} />
    </section>
  );
}
