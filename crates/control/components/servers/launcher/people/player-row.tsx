import { blockLauncherPlayer, deleteLauncherPlayer, resetPlayerPassword, type LauncherPlayerView } from "@volt/api";
import { Ban, CircleCheck, Ellipsis, KeyRound, Shirt, Trash2 } from "lucide-react";
import { useState } from "react";
import { useFormatter, useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { WardrobeDialog } from "@/components/servers/launcher/people/wardrobe-dialog";
import { PlayerHead } from "@/components/servers/players/player-head";
import { useNow } from "@/components/servers/console/use-now";
import { useNotify } from "@/components/servers/plugins/toasts";
import { ConfirmDialog } from "@/components/storage/confirm-dialog";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

/** A player's account with what the owner can do about it. */
export function PlayerRow({ player, onChanged }: { player: LauncherPlayerView; onChanged: () => Promise<void> }) {
  const t = useTranslations("launcher");
  const format = useFormatter();
  const now = useNow(30_000);
  const notify = useNotify();
  const actionMessage = useActionMessage();
  const [pending, setPending] = useState(false);
  const [removing, setRemoving] = useState(false);
  const [dressing, setDressing] = useState(false);
  const [code, setCode] = useState("");
  const [showing, setShowing] = useState(false);
  const { id, name, blocked, seenAt } = player;

  const run = async (work: () => Promise<unknown>) => {
    setPending(true);
    try {
      await work();
      await onChanged();
    } catch (failure) {
      notify({ title: actionMessage(failure) ?? "", variant: "destructive" });
    } finally {
      setPending(false);
    }
  };
  const seen = seenAt ? (now === null ? "" : t("people.seen", { ago: format.relativeTime(new Date(seenAt * 1000), new Date(now)) })) : t("people.never");
  return (
    <li data-gaze className="flex min-w-0 items-center gap-3 px-5 py-2 @xl:px-6">
      <PlayerHead name={name} size={32} look="hover" />
      <div className="min-w-0 flex-1">
        <p className="flex items-center gap-2 text-sm font-medium">
          <span className="truncate">{name}</span>
          {blocked && <Badge variant="destructive">{t("people.blocked")}</Badge>}
        </p>
        <p className="truncate text-xs text-muted-foreground">{seen}</p>
      </div>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button size="icon" variant="ghost" className="shrink-0" disabled={pending} aria-label={t("people.menu", { name })}>
            <Ellipsis />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem onSelect={() => setDressing(true)}>
            <Shirt /> {t("people.wardrobe")}
          </DropdownMenuItem>
          <DropdownMenuItem
            onSelect={() =>
              void run(async () => {
                setCode((await resetPlayerPassword({ id })).code);
                setShowing(true);
              })
            }
          >
            <KeyRound /> {t("people.reset")}
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => void run(() => blockLauncherPlayer({ id, blocked: !blocked }))}>
            {blocked ? <CircleCheck /> : <Ban />} {t(blocked ? "people.unblock" : "people.block")}
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem variant="destructive" onSelect={() => setRemoving(true)}>
            <Trash2 /> {t("people.delete")}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <Dialog open={showing} onOpenChange={setShowing}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t("reset.title", { name })}</DialogTitle>
            <DialogDescription>{t("reset.text")}</DialogDescription>
          </DialogHeader>
          <div className="flex items-center gap-1 rounded-xl border bg-background/60 pr-1 pl-4">
            <code className="flex-1 py-3 text-lg tracking-wider">{code}</code>
            <CopyButton text={code} label={t("reset.copy")} copiedLabel={t("people.copied")} failedLabel={t("people.copyFailed")} className="border-0 bg-transparent" />
          </div>
        </DialogContent>
      </Dialog>
      <WardrobeDialog player={player} open={dressing} onClose={() => setDressing(false)} onChanged={onChanged} />
      <ConfirmDialog
        open={removing}
        title={t("remove.title", { name })}
        text={t("remove.text")}
        confirm={t("remove.submit")}
        cancel={t("remove.cancel")}
        pending={pending}
        destructive
        onClose={() => setRemoving(false)}
        onConfirm={() => void run(() => deleteLauncherPlayer({ id })).then(() => setRemoving(false))}
      />
    </li>
  );
}
