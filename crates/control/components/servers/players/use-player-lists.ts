import { managePlayer, readPlayerLists, type ManagePlayer, type PlayerList, type PlayerListsView } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { useNotify } from "@/components/servers/plugins/toasts";
import type { RunLabel } from "@/components/servers/run-badge";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

type DoneText = "kick" | `${"add" | "remove"}.${PlayerList}`;

/** The text of `servers.players.done` that says what a change did. */
const doneText = ({ action, list }: Omit<ManagePlayer, "id">): DoneText =>
  action === "kick" || !list ? "kick" : `${action}.${list}`;

/** Loads the player lists while `enabled`, again in each `phase`, since a start may rewrite them, and applies changes one at a time, with a toast for each. */
export function usePlayerLists(serverId: string, enabled: boolean, phase: RunLabel) {
  const actionMessage = useActionMessage();
  const t = useTranslations("servers.players");
  const text = useServerText();
  const notify = useNotify();
  const router = useRouter();
  const [lists, setLists] = useState<PlayerListsView>();
  const [loadError, setLoadError] = useState<string>();
  const [pending, setPending] = useState(false);
  const latest = useRef(0);

  const refresh = useCallback(async () => {
    const ticket = ++latest.current;
    try {
      const next = await readPlayerLists({ id: serverId });
      if (ticket !== latest.current) return;
      setLists(next);
      setLoadError(undefined);
    } catch (failure) {
      if (ticket === latest.current) setLoadError(actionMessage(failure));
    }
  }, [serverId]);

  useEffect(() => {
    if (enabled) void refresh();
  }, [enabled, refresh, phase]);

  /** Resolves to whether the change went through. */
  const manage = async (change: Omit<ManagePlayer, "id">): Promise<boolean> => {
    setPending(true);
    try {
      await managePlayer({ id: serverId, ...change });
      notify({ title: t(`done.${doneText(change)}`, { name: change.name }) });
      return true;
    } catch (failure) {
      notify({ title: text(actionMessage(failure) ?? ""), variant: "destructive", duration: 10_000 });
      return false;
    } finally {
      setPending(false);
      if (enabled) await refresh();
      router.refresh();
    }
  };

  return { lists, loadError, pending, manage };
}
