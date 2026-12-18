import { RotateCw, Save } from "lucide-react";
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

import { toInput, type DiffLine } from "./draft";
import { isSecret, TAB_IDS } from "./schema";

const MASK = "••••••";

/** A value as the dialog lists it: secrets masked, an empty value named. */
const shown = (key: string, value: string | undefined, empty: string) =>
  value === undefined ? "" : isSecret(key) ? MASK : toInput(value) || empty;

interface DiffDialogProps {
  open: boolean;
  lines: DiffLine[];
  pending: boolean;
  error?: string;
  onConfirm: () => void;
  onCancel: () => void;
}

/** Every change before it is written: `key: old → new`, `+ key = value`, `- key`, by sub-tab. */
export function DiffDialog({ open, lines, pending, error, onConfirm, onCancel }: DiffDialogProps) {
  const t = useTranslations("properties");
  return (
    <Dialog open={open} onOpenChange={(next) => !next && !pending && onCancel()}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>{t("diff.title")}</DialogTitle>
          <DialogDescription>{t("diff.text", { count: lines.length })}</DialogDescription>
        </DialogHeader>
        <div className="max-h-[55vh] space-y-4 overflow-y-auto pr-1">
          {TAB_IDS.filter((tab) => lines.some((line) => line.tab === tab)).map((tab) => (
            <section key={tab} className="space-y-1.5">
              <h3 className="text-xs font-medium tracking-wide text-muted-foreground uppercase">{t(`tabs.${tab}`)}</h3>
              <ul className="space-y-1 rounded-lg border bg-muted/30 p-3 font-mono text-xs leading-relaxed">
                {lines
                  .filter((line) => line.tab === tab)
                  .map((line) => (
                    <li key={line.key} className="break-all">
                      {line.kind === "added" && (
                        <span className="text-link">+ {line.key} = {shown(line.key, line.after, t("diff.empty"))}</span>
                      )}
                      {line.kind === "removed" && <span className="text-danger">- {line.key}</span>}
                      {line.kind === "changed" && (
                        <>
                          <span className="text-foreground">{line.key}</span>:{" "}
                          <span className="text-muted-foreground line-through">{shown(line.key, line.before, t("diff.empty"))}</span> →{" "}
                          <span className="text-link">{shown(line.key, line.after, t("diff.empty"))}</span>
                        </>
                      )}
                    </li>
                  ))}
              </ul>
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
