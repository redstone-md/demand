import { useEffect, useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";

import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

interface NameDialogProps {
  open: boolean;
  title: string;
  description?: string;
  label: string;
  initial: string;
  submit: string;
  pending: boolean;
  error?: string;
  onClose: () => void;
  /** Resolves true when the name was taken, which closes the dialog. */
  onSubmit: (name: string) => Promise<boolean>;
}

/** Asks for one name: a new folder, or a new name for an entry. */
export function NameDialog(props: NameDialogProps) {
  const { open, title, description, label, initial, submit, pending, error, onClose, onSubmit } = props;
  const t = useTranslations("servers.files");
  const [name, setName] = useState(initial);
  useEffect(() => {
    if (open) setName(initial);
  }, [open, initial]);

  const send = async (event: FormEvent) => {
    event.preventDefault();
    if (name.trim() && (await onSubmit(name.trim()))) onClose();
  };

  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()}>
      <DialogContent showCloseButton={false} className="rounded-2xl">
        <form onSubmit={send} className="grid gap-4">
          <DialogHeader>
            <DialogTitle className="break-all">{title}</DialogTitle>
            {description && <DialogDescription>{description}</DialogDescription>}
          </DialogHeader>
          <div className="grid gap-2">
            <Label htmlFor="file-name">{label}</Label>
            <Input
              id="file-name"
              value={name}
              onChange={(event) => setName(event.target.value)}
              maxLength={255}
              autoComplete="off"
              spellCheck={false}
              aria-invalid={error ? true : undefined}
              autoFocus
            />
            {error && <p className="text-sm text-danger">{error}</p>}
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              {t("cancel")}
            </Button>
            <Button type="submit" disabled={pending || !name.trim()}>
              {submit}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

interface DeleteDialogProps {
  name: string | null;
  folder: boolean;
  pending: boolean;
  error?: string;
  onClose: () => void;
  onConfirm: () => Promise<boolean>;
}

/** Confirms a deletion, which the machine cannot undo. */
export function DeleteDialog({ name, folder, pending, error, onClose, onConfirm }: DeleteDialogProps) {
  const t = useTranslations("servers.files");
  return (
    <AlertDialog open={name !== null} onOpenChange={(next) => !next && onClose()}>
      <AlertDialogContent className="rounded-2xl">
        <AlertDialogHeader>
          <AlertDialogTitle className="break-all">{t("deleteTitle", { name: name ?? "" })}</AlertDialogTitle>
          <AlertDialogDescription>{folder ? t("deleteFolder") : t("deleteFile")}</AlertDialogDescription>
        </AlertDialogHeader>
        {error && <p className="text-sm text-danger">{error}</p>}
        <AlertDialogFooter>
          <AlertDialogCancel>{t("cancel")}</AlertDialogCancel>
          {/* A plain button: the dialog closes only once the agent confirms the deletion. */}
          <Button
            variant="destructive"
            disabled={pending}
            onClick={async () => {
              if (await onConfirm()) onClose();
            }}
          >
            {t("delete")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
