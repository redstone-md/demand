import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { PlayerHead } from "@/components/servers/players/player-head";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

interface BanDialogProps {
  /** The player to ban; `null` keeps the dialog closed. */
  name: string | null;
  pending: boolean;
  onClose: () => void;
  onConfirm: (name: string, reason: string) => void;
}

/** Confirms a ban and takes its reason, which the game shows to the player. */
export function BanDialog({ name, pending, onClose, onConfirm }: BanDialogProps) {
  const t = useTranslations("servers.players");
  return (
    <AlertDialog open={name !== null} onOpenChange={(open) => !open && !pending && onClose()}>
      <AlertDialogContent>
        <form
          className="grid gap-4"
          onSubmit={(event) => {
            event.preventDefault();
            if (name) onConfirm(name, String(new FormData(event.currentTarget).get("reason") ?? ""));
          }}
        >
          <AlertDialogHeader>
            {name && <PlayerHead name={name} size={48} look="always" className="mb-1 max-sm:mx-auto" />}
            <AlertDialogTitle className="max-w-full truncate">{t("banTitle", { name: name ?? "" })}</AlertDialogTitle>
            <AlertDialogDescription>{t("banText")}</AlertDialogDescription>
          </AlertDialogHeader>
          <div className="grid gap-2">
            <Label htmlFor="ban-reason">{t("reason")}</Label>
            <Input id="ban-reason" name="reason" maxLength={200} autoComplete="off" />
          </div>
          <AlertDialogFooter>
            <AlertDialogCancel type="button" disabled={pending}>
              {t("cancel")}
            </AlertDialogCancel>
            <Button type="submit" variant="destructive" disabled={pending}>
              {pending && <CubeSpinner />}
              {t("ban")}
            </Button>
          </AlertDialogFooter>
        </form>
      </AlertDialogContent>
    </AlertDialog>
  );
}
