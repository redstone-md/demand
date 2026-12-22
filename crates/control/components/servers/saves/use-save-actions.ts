import { deleteSave, duplicateSave, renameSave, switchSave, type SaveJob, type SaveView } from "@volt/api";
import { useCallback, useState } from "react";
import { useTranslations } from "use-intl";

import { useNotify } from "@/components/servers/plugins/toasts";
import type { PlayState } from "@/components/servers/saves/play-now";
import type { SaveAction } from "@/components/servers/saves/save-card";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface Asked {
  action: Exclude<SaveAction, "duplicate">;
  save: SaveView;
  open: boolean;
}

/** What the cards' buttons do. Renaming, deleting and restarting ask first; the rest starts at once. */
export function useSaveActions(serverId: string, state: PlayState, track: (job: SaveJob) => void, refresh: () => Promise<void>) {
  const t = useTranslations("saves");
  const notify = useNotify();
  const actionMessage = useActionMessage();
  // The question keeps its save while it closes, so its text does not vanish first.
  const [asked, setAsked] = useState<Asked>();
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();

  const close = useCallback(() => setAsked((current) => current && { ...current, open: false }), []);
  const run = async (work: () => Promise<void>): Promise<boolean> => {
    setPending(true);
    setError(undefined);
    try {
      await work();
      return true;
    } catch (failure) {
      setError(actionMessage(failure));
      return false;
    } finally {
      setPending(false);
    }
  };
  /** Runs work that has no dialog to show its error. */
  const start = async (work: () => Promise<SaveJob>) => {
    try {
      track(await work());
    } catch (failure) {
      notify({ title: actionMessage(failure) ?? "", variant: "destructive" });
    }
  };

  const play = (save: string) => start(() => switchSave({ id: serverId, save, restart: state.running }));
  const ask = (action: SaveAction, save: SaveView) => {
    if (action === "duplicate") return void start(() => duplicateSave({ id: serverId, save: save.id }));
    // Nothing stops and nothing is lost: the other save is one click away.
    if (action === "switch" && !state.running) return void play(save.id);
    if (action === "switch" && !state.power) return notify({ title: t("switch.noPower"), variant: "destructive" });
    setError(undefined);
    setAsked({ action, save, open: true });
  };

  return {
    asked,
    pending,
    error,
    ask,
    close,
    play,
    rename: (name: string) =>
      run(async () => {
        if (!asked) return;
        await renameSave({ id: serverId, save: asked.save.id, name });
        await refresh();
        notify({ title: t("jobs.renamed") });
      }),
    remove: () =>
      run(async () => {
        if (!asked) return;
        await deleteSave({ id: serverId, save: asked.save.id });
        close();
        await refresh();
        notify({ title: t("jobs.deleted") });
      }),
    switchNow: () =>
      run(async () => {
        if (!asked) return;
        track(await switchSave({ id: serverId, save: asked.save.id, restart: true }));
        close();
      }),
  };
}
