import { reloadPlugin, removePlugin, togglePlugin, type CatalogHit, type InstalledItem, type Notice, type PluginJob } from "@volt/api";
import { useCallback, useState } from "react";
import { useTranslations } from "use-intl";

import { itemTitle } from "@/components/servers/plugins/format";
import type { InstallChoice, InstallTarget } from "@/components/servers/plugins/install-dialog";
import { useNotify } from "@/components/servers/plugins/toasts";
import { usePluginJobs } from "@/components/servers/plugins/use-plugin-jobs";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** Installs, updates, toggles and removals of the plugins tab, with their toasts. */
export function usePluginActions(serverId: string, refresh: () => Promise<void>) {
  const actionMessage = useActionMessage();
  const serverText = useServerText();
  const t = useTranslations("plugins");
  const notify = useNotify();
  const [dialog, setDialog] = useState<InstallTarget | null>(null);
  const [removing, setRemoving] = useState<InstalledItem | null>(null);
  const [removePending, setRemovePending] = useState(false);
  const [removeError, setRemoveError] = useState<string>();

  const finished = useCallback(
    (job: PluginJob) => {
      notify(
        job.state === "done"
          ? { title: t("jobs.done", { project: job.title }), description: job.message }
          : { title: t("jobs.failed"), description: job.message, variant: "destructive", duration: 10_000 },
      );
      void refresh();
    },
    [notify, refresh, t],
  );
  const jobs = usePluginJobs(serverId, finished);

  const install = useCallback(
    async (choice: Omit<InstallChoice, "version"> & { version?: string | null }) => {
      try {
        await jobs.start(choice);
      } catch (error) {
        notify({ title: t("jobs.failed"), description: actionMessage(error), variant: "destructive" });
      }
    },
    [jobs, notify, t],
  );

  const quickInstall = (hit: CatalogHit) => void install({ project: hit.projectId, dependencies: true });
  const installMany = async (hits: CatalogHit[]) => {
    for (const hit of hits) await install({ project: hit.projectId, dependencies: true });
  };
  const details = (hit: CatalogHit) => setDialog({ project: hit.projectId, title: hit.title });
  const update = (item: InstalledItem) => {
    if (!item.project) return;
    setDialog({ project: item.project.id, title: item.project.title, preferred: item.update?.id, update: true });
  };
  const updateAll = async (items: InstalledItem[]) => {
    for (const item of items) {
      if (item.project && item.update) await install({ project: item.project.id, version: item.update.id, dependencies: true });
    }
  };

  const change = async (item: InstalledItem, send: () => Promise<Notice>) => {
    try {
      const { message } = await send();
      notify({ title: itemTitle(item), description: serverText(message) });
    } catch (error) {
      notify({ title: actionMessage(error) ?? "", variant: "destructive" });
    }
    await refresh();
  };
  const toggle = (item: InstalledItem) =>
    change(item, () => togglePlugin({ id: serverId, file: item.fileName, enabled: !item.enabled }));
  const reload = (item: InstalledItem) => change(item, () => reloadPlugin({ id: serverId, file: item.fileName }));

  const remove = async (item: InstalledItem) => {
    setRemovePending(true);
    setRemoveError(undefined);
    try {
      await removePlugin({ id: serverId, file: item.fileName });
      setRemoving(null);
      await refresh();
    } catch (error) {
      setRemoveError(actionMessage(error));
    } finally {
      setRemovePending(false);
    }
  };

  return {
    jobs,
    dialog,
    closeDialog: () => setDialog(null),
    submitDialog: (choice: InstallChoice) => void install(choice),
    quickInstall,
    installMany,
    details,
    update,
    updateAll,
    toggle,
    reload,
    removing,
    askRemove: (item: InstalledItem) => {
      setRemoveError(undefined);
      setRemoving(item);
    },
    closeRemove: () => setRemoving(null),
    remove,
    removePending,
    removeError,
  };
}
