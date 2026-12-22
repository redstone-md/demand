import type { SaveView } from "@volt/api";
import { TriangleAlert } from "lucide-react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { NameDialog } from "@/components/servers/files/file-dialogs";
import type { PlayState } from "@/components/servers/saves/play-now";
import type { useSaveActions } from "@/components/servers/saves/use-save-actions";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";

interface SaveDialogsProps {
  actions: ReturnType<typeof useSaveActions>;
  state: PlayState;
  /** The save in play, which a switch puts away. */
  active?: SaveView;
}

/** The questions before a save is renamed, deleted, or played while the server runs. */
export function SaveDialogs({ actions, state, active }: SaveDialogsProps) {
  const t = useTranslations("saves");
  const { asked, pending, error, close } = actions;
  const nameOf = (save?: SaveView) => save?.name || t("facts.unnamed");
  const name = nameOf(asked?.save);
  const open = (action: string) => asked?.open === true && asked.action === action;
  return (
    <>
      <NameDialog
        open={open("rename")}
        title={t("rename.title")}
        label={t("rename.label")}
        initial={asked?.save.name ?? ""}
        submit={t("actions.save")}
        pending={pending}
        error={error}
        onClose={close}
        onSubmit={actions.rename}
      />
      <ConfirmDialog
        open={open("delete")}
        title={t("delete.title", { name })}
        text={t("delete.text", { size: formatBytes(asked?.save.bytes ?? 0) })}
        confirm={t("delete.confirm")}
        cancel={t("actions.cancel")}
        pending={pending}
        error={error}
        destructive
        onClose={close}
        onConfirm={() => void actions.remove()}
      />
      <ConfirmDialog
        open={open("switch")}
        title={t("switch.title", { name })}
        text={t("switch.running", { from: nameOf(active) })}
        confirm={t("switch.restart")}
        cancel={t("actions.cancel")}
        pending={pending}
        error={error}
        onClose={close}
        onConfirm={() => void actions.switchNow()}
      >
        {state.players > 0 && (
          <p className="flex items-start gap-2 rounded-xl border border-chart-4/30 bg-chart-4/10 px-4 py-3 text-sm">
            <TriangleAlert className="mt-0.5 size-4 shrink-0 text-chart-4" aria-hidden="true" /> {t("switch.players", { count: state.players })}
          </p>
        )}
      </ConfirmDialog>
    </>
  );
}
