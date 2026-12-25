import { useState, type FormEvent, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";

interface VoiceFormProps {
  title: string;
  text?: string;
  submit: string;
  destructive?: boolean;
  /** Returns what went wrong; the dialog closes when nothing did. */
  onSubmit: (values: FormData) => Promise<string | undefined>;
  onClose: () => void;
  children?: ReactNode;
}

/** A dialog with one form; mounted while it is open. */
export function VoiceForm({ title, text, submit, destructive, onSubmit, onClose, children }: VoiceFormProps) {
  const t = useTranslations("voice");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  const send = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError(undefined);
    const failure = await onSubmit(new FormData(event.currentTarget));
    setBusy(false);
    setError(failure);
    if (!failure) onClose();
  };
  return (
    <Dialog open onOpenChange={(open) => !open && !busy && onClose()}>
      <DialogContent className="sm:max-w-md">
        <form className="grid min-w-0 gap-5" onSubmit={send}>
          <DialogHeader>
            <DialogTitle className="min-w-0 break-words">{title}</DialogTitle>
            <DialogDescription>{text}</DialogDescription>
          </DialogHeader>
          {children}
          {error && (
            <p role="alert" className="text-sm text-danger">
              {error}
            </p>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" disabled={busy} onClick={onClose}>
              {t("cancel")}
            </Button>
            <Button type="submit" variant={destructive ? "destructive" : "default"} disabled={busy}>
              {busy && <CubeSpinner />}
              {submit}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

/** A labelled control with a hint under it. */
export function VoiceField({ id, label, hint, children }: { id: string; label: string; hint?: string; children: ReactNode }) {
  return (
    <div className="grid min-w-0 gap-2">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
    </div>
  );
}
