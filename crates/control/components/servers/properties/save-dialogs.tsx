import { ArrowRight, ImageOff, RotateCw, Save } from "lucide-react";
import { useTranslations } from "use-intl";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";

import { ChangeList } from "./changes/change-list";
import { counts, diff } from "./draft";
import { useEditor } from "./editor-context";
import { SECTIONS } from "./schema";

interface DiffDialogProps {
  open: boolean;
  pending: boolean;
  error?: string;
  onConfirm: () => void;
  onCancel: () => void;
}

/** Every change before it is written, by section. */
export function DiffDialog({ open, pending, error, onConfirm, onCancel }: DiffDialogProps) {
  const t = useTranslations("properties");
  const { draft, saved } = useEditor();
  const lines = diff(draft, saved);
  return (
    <Dialog open={open} onOpenChange={(next) => !next && !pending && onCancel()}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>{t("diff.title")}</DialogTitle>
          <DialogDescription>{t("diff.text", { count: counts(draft).total })}</DialogDescription>
        </DialogHeader>
        <div className="max-h-[55vh] space-y-4 overflow-y-auto pr-1">
          {draft.icon !== undefined && (
            <section className="space-y-1.5">
              <h3 className="text-xs font-medium text-muted-foreground">{t("icon.title")}</h3>
              <div className="flex items-center gap-3 rounded-xl border bg-background/40 p-3">
                <IconShot icon={saved.icon} />
                <ArrowRight className="size-4 text-muted-foreground" aria-hidden="true" />
                <IconShot icon={draft.icon} />
              </div>
            </section>
          )}
          {SECTIONS.filter(({ id }) => lines.some((line) => line.section === id)).map(({ id }) => (
            <section key={id} className="space-y-1.5">
              <h3 className="text-xs font-medium text-muted-foreground">{t(`sections.${id}`)}</h3>
              <ChangeList lines={lines.filter((line) => line.section === id)} />
            </section>
          ))}
        </div>
        {error && <p className="text-sm text-danger" role="alert">{error}</p>}
        <DialogFooter>
          <Button variant="outline" onClick={onCancel} disabled={pending}>
            {t("diff.cancel")}
          </Button>
          <Button onClick={onConfirm} disabled={pending}>
            <Save /> {pending ? t("saving") : t("diff.confirm")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function IconShot({ icon }: { icon?: string | null }) {
  if (icon) return <img src={icon} alt="" width={48} height={48} className="size-12 rounded-md [image-rendering:pixelated]" />;
  return (
    <span className="grid size-12 place-items-center rounded-md border border-dashed text-muted-foreground">
      <ImageOff className="size-5" aria-hidden="true" />
    </span>
  );
}

/** After a save while the game runs: it reads the file only at start. */
export function RestartDialog({ open, onLater, onRestart }: { open: boolean; onLater: () => void; onRestart: () => void }) {
  const t = useTranslations("properties.restart");
  return (
    <AlertDialog open={open} onOpenChange={(next) => !next && onLater()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("text")}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel onClick={onLater}>{t("later")}</AlertDialogCancel>
          <AlertDialogAction onClick={onRestart}>
            <RotateCw /> {t("now")}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
