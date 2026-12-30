import type { InstalledItem, PlatformView, PluginJob } from "@volt/api";
import { Info, RefreshCw, Upload, UploadCloud } from "lucide-react";
import { useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { SavePackDialog } from "@/components/packs/save-pack-dialog";
import { CatalogPanel } from "@/components/servers/plugins/catalog-panel";
import { InstallDialog } from "@/components/servers/plugins/install-dialog";
import { PluginSheet } from "@/components/servers/plugins/settings/plugin-sheet";
import { InstalledList } from "@/components/servers/plugins/installed-list";
import { RemoveDialog } from "@/components/servers/plugins/remove-dialog";
import { Toasts } from "@/components/servers/plugins/toasts";
import { useInstalled } from "@/components/servers/plugins/use-installed";
import { usePluginActions } from "@/components/servers/plugins/use-plugin-actions";
import { usePluginUpload } from "@/components/servers/plugins/use-plugin-upload";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

interface PluginsPanelProps {
  serverId: string;
  serverName: string;
  platform: PlatformView;
  maxUpload: number;
  maxPart: number;
  /** Whether the game runs now. */
  online: boolean;
}

/** The Plugins (or Mods) tab of a server: the installed files and the catalog. */
export function PluginsPanel(props: PluginsPanelProps) {
  return (
    <Toasts>
      <Panel {...props} />
    </Toasts>
  );
}

function Panel({ serverId, serverName, platform, maxUpload, maxPart, online }: PluginsPanelProps) {
  const t = useTranslations("plugins");
  const [tab, setTab] = useState("installed");
  const installed = useInstalled(serverId, true);
  const actions = usePluginActions(serverId, installed.refresh);
  const uploads = usePluginUpload({ serverId, folder: platform.folder, extension: platform.extension, maxUpload, maxPart }, () => void installed.refresh());
  const [opened, setOpened] = useState<InstalledItem | null>(null);
  const picker = useRef<HTMLInputElement>(null);
  const projects = new Set(
    (installed.view?.items ?? []).flatMap((item) => (item.project ? [item.project.id] : [])),
  );
  const running = actions.jobs.jobs.filter((job) => job.state === "running");

  return (
    <section
      aria-label={t("title", { kind: platform.kind })}
      className="relative flex flex-col overflow-clip rounded-2xl border bg-card"
      {...uploads.drop}
    >
      <header className="flex flex-wrap items-start justify-between gap-3 border-b px-4 py-4">
        <div className="min-w-0">
          <h2 className="text-lg font-semibold">{t("title", { kind: platform.kind })}</h2>
          <p className="max-w-2xl text-sm text-muted-foreground">{t("lead", { kind: platform.kind, folder: platform.folder, catalog: platform.catalog, extension: platform.extension })}</p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button size="sm" variant="outline" onClick={() => void installed.refresh()} disabled={installed.loading}>
            <RefreshCw className={installed.loading ? "animate-spin motion-reduce:animate-none" : undefined} /> {t("refresh")}
          </Button>
          {platform.kind === "mods" && <SavePackDialog serverId={serverId} serverName={serverName} />}
          <Button size="sm" onClick={() => picker.current?.click()} disabled={uploads.busy}>
            <Upload /> {t("upload")}
          </Button>
          <input
            ref={picker}
            type="file"
            accept={platform.extension}
            multiple
            className="hidden"
            tabIndex={-1}
            aria-hidden="true"
            onChange={(event) => {
              const files = Array.from(event.target.files ?? []);
              // Reset so the same file can be picked again.
              event.target.value = "";
              void uploads.upload(files);
            }}
          />
        </div>
      </header>
      {!platform.gameVersion && !platform.live && (
        <p className="flex items-center gap-2 border-b px-4 py-2 text-xs text-muted-foreground">
          <Info className="size-3.5 shrink-0" aria-hidden="true" /> {t("versionUnknown", { software: platform.software })}
        </p>
      )}
      {running.map((job) => (
        <JobStrip key={job.id} job={job} />
      ))}
      <Tabs value={tab} onValueChange={setTab} className="gap-0">
        <div className="border-b px-4 py-3">
          <TabsList aria-label={t("tabs.label")}>
            <TabsTrigger value="installed">
              {t("tabs.installed")}
              <span className="rounded-full bg-muted px-1.5 text-xs tabular-nums">{installed.view?.items.length ?? "…"}</span>
            </TabsTrigger>
            <TabsTrigger value="catalog">{t("tabs.catalog")}</TabsTrigger>
          </TabsList>
        </div>
        <TabsContent value="installed">
          <InstalledList
            platform={platform}
            view={installed.view}
            loading={installed.loading}
            error={installed.error}
            busy={(item) => Boolean(item.project && actions.jobs.installing(item.project.id, item.project.slug))}
            onUpdate={actions.update}
            onUpdateAll={(items) => void actions.updateAll(items)}
            onToggle={(item) => void actions.toggle(item)}
            onRemove={actions.askRemove}
            onOpen={platform.live ? setOpened : undefined}
            onReload={platform.live && online ? (item) => void actions.reload(item) : undefined}
            onOpenCatalog={() => setTab("catalog")}
          />
        </TabsContent>
        <TabsContent value="catalog">
          <CatalogPanel
            serverId={serverId}
            platform={platform}
            isInstalled={(id) => projects.has(id)}
            isInstalling={actions.jobs.installing}
            onInstall={actions.quickInstall}
            onDetails={actions.details}
            onInstallMany={(hits) => void actions.installMany(hits)}
          />
        </TabsContent>
      </Tabs>
      {uploads.dragging && (
        <div className="pointer-events-none absolute inset-0 z-20 flex flex-col items-center justify-center gap-2 rounded-2xl border-2 border-dashed border-primary bg-background/90 text-center">
          <UploadCloud className="size-10 text-primary" aria-hidden="true" />
          <p className="text-lg font-medium">{t("dropTitle", { folder: platform.folder, extension: platform.extension })}</p>
          <p className="text-sm text-muted-foreground">{t("dropText", { server: serverName })}</p>
        </div>
      )}
      <InstallDialog
        serverId={serverId}
        platform={platform}
        target={actions.dialog}
        onClose={actions.closeDialog}
        onSubmit={actions.submitDialog}
      />
      <PluginSheet serverId={serverId} item={opened} online={online} onClose={() => setOpened(null)} />
      <RemoveDialog
        item={actions.removing}
        pending={actions.removePending}
        error={actions.removeError}
        onClose={actions.closeRemove}
        onConfirm={(item) => void actions.remove(item)}
      />
    </section>
  );
}

function JobStrip({ job }: { job: PluginJob }) {
  const t = useTranslations("plugins.jobs");
  return (
    <div role="status" className="flex items-center gap-3 border-b bg-primary/5 px-4 py-2 text-sm">
      <CubeSpinner className="shrink-0 text-primary" />
      <span className="min-w-0 flex-1 truncate">
        {t("running", { project: job.title })} · <span className="text-muted-foreground">{job.message}</span>
      </span>
      <Progress value={job.progress} className="w-32" aria-label={job.message} />
    </div>
  );
}
