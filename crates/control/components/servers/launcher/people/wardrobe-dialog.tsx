import { dressLauncherPlayer, type LauncherPlayerView, type SkinPart } from "@volt/api";
import { Shirt, Upload, X } from "lucide-react";
import { useId, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { SkinFigure } from "@/components/servers/launcher/people/skin-figure";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface WardrobeDialogProps {
  player: LauncherPlayerView;
  open: boolean;
  onClose: () => void;
  onChanged: () => Promise<void>;
}

/** A player's skin and cape. Players change the skin in the launcher; the cape is the owner's to give. */
export function WardrobeDialog({ player, open, onClose, onChanged }: WardrobeDialogProps) {
  const t = useTranslations("launcher.wardrobe");
  const id = useId();
  const actionMessage = useActionMessage();
  const picker = useRef<HTMLInputElement>(null);
  const choosing = useRef<SkinPart>("skin");
  /** The arms for a skin yet to be chosen; until then as on the one worn. A stored skin has its own. */
  const [chosen, setChosen] = useState<boolean>();
  const slim = player.ownSkin ? player.slim : (chosen ?? player.slim);
  const [pending, setPending] = useState(false);
  const [failure, setFailure] = useState<unknown>();
  const worn = { skin: player.skinUrl, cape: player.capeUrl };

  const dress = async (part: SkinPart, file: File | null | (() => Promise<File>), thin = slim) => {
    setPending(true);
    setFailure(undefined);
    try {
      await dressLauncherPlayer({ id: player.id, part, file: typeof file === "function" ? await file() : file, slim: thin });
      await onChanged();
      // Only now does the player carry the arms of the new skin.
      if (part === "skin") setChosen(undefined);
    } catch (error) {
      setFailure(error);
    } finally {
      setPending(false);
    }
  };
  /** The arms are a mark of the stored skin, so the same picture is put on again. */
  const thinner = async (thin: boolean) => {
    const url = worn.skin;
    if (!url || !player.ownSkin) return setChosen(thin);
    const same = async () => new File([await (await fetch(url)).blob()], "skin.png", { type: "image/png" });
    await dress("skin", same, thin);
  };
  const error = failure ? (actionMessage(failure, "file") ?? actionMessage(failure)) : undefined;
  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("title", { name: player.name })}</DialogTitle>
          <DialogDescription>{t("text")}</DialogDescription>
        </DialogHeader>
        <div className="grid items-center gap-5 sm:grid-cols-[11rem_minmax(0,1fr)]">
          <div className="grid h-48 place-items-center rounded-2xl border bg-background/60">
            {worn.skin || worn.cape ? <SkinFigure skin={worn.skin} slim={slim} cape={worn.cape} /> : <Shirt className="size-10 text-muted-foreground" aria-hidden="true" />}
          </div>
          <div className="grid gap-4">
            {(["skin", "cape"] as const).map((part) => (
              <div key={part} className="flex items-center gap-2">
                <div className="min-w-0 flex-1">
                  <p className="text-sm font-medium">{t(part)}</p>
                  <p className="text-xs text-muted-foreground">{part === "skin" && !player.ownSkin ? t("skinDefault") : t(`${part}Hint`)}</p>
                </div>
                {(part === "skin" ? player.ownSkin : worn.cape) && (
                  <Button type="button" size="icon" variant="ghost" disabled={pending} aria-label={t(`${part}Off`)} title={t(`${part}Off`)} onClick={() => void dress(part, null)}>
                    <X />
                  </Button>
                )}
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  disabled={pending}
                  onClick={() => {
                    choosing.current = part;
                    picker.current?.click();
                  }}
                >
                  <Upload /> {t("choose")}
                </Button>
              </div>
            ))}
            <div className="flex items-center justify-between gap-3">
              <Label htmlFor={`${id}-slim`}>{t("slim")}</Label>
              <Switch id={`${id}-slim`} checked={slim} disabled={pending} onCheckedChange={(on) => void thinner(on)} />
            </div>
          </div>
        </div>
        {error && (
          <p role="alert" className="text-sm text-danger">
            {error}
          </p>
        )}
        <input
          ref={picker}
          type="file"
          accept="image/png"
          className="hidden"
          tabIndex={-1}
          aria-hidden="true"
          onChange={(event) => {
            const file = event.target.files?.[0];
            event.target.value = "";
            if (file) void dress(choosing.current, file);
          }}
        />
      </DialogContent>
    </Dialog>
  );
}
