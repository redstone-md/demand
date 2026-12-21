import { replaceDnsToken, type ZoneView } from "@volt/api";
import { Loader2 } from "lucide-react";
import { useEffect, useId, useState, type FormEvent, type ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface ReplaceTokenDialogProps {
  zone: ZoneView;
  /** The button that opens the dialog; focus returns to it on close. */
  children: ReactNode;
}

/** Swaps a zone's token, such as after it was rolled; the server accepts only a token that reaches the same zone. */
export function ReplaceTokenDialog({ zone, children }: ReplaceTokenDialogProps) {
  const actionMessage = useActionMessage();
  const t = useTranslations("domains.replace");
  const router = useRouter();
  const id = useId();
  const [open, setOpen] = useState(false);
  const onClose = () => setOpen(false);
  const [token, setToken] = useState("");
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  // A reopened dialog never shows the last token or error.
  useEffect(() => {
    if (open) {
      setToken("");
      setError(undefined);
    }
  }, [open]);

  const send = async (event: FormEvent) => {
    event.preventDefault();
    setPending(true);
    setError(undefined);
    try {
      await replaceDnsToken({ id: zone.id, token });
      onClose();
      router.refresh();
    } catch (failure) {
      setError(actionMessage(failure, "token"));
    } finally {
      setPending(false);
    }
  };

  return (
    <Dialog open={open} onOpenChange={(next) => (next ? setOpen(true) : !pending && onClose())}>
      <DialogTrigger asChild>{children}</DialogTrigger>
      <DialogContent showCloseButton={false} className="rounded-2xl">
        <form onSubmit={send} className="grid gap-4">
          <DialogHeader>
            <DialogTitle className="break-all">{t("title", { name: zone.name })}</DialogTitle>
            <DialogDescription>{t("text")}</DialogDescription>
          </DialogHeader>
          <div className="grid gap-2">
            <Label htmlFor={`${id}-token`}>{t("token")}</Label>
            <Input
              id={`${id}-token`}
              type="password"
              autoComplete="off"
              value={token}
              readOnly={pending}
              aria-invalid={error ? true : undefined}
              aria-describedby={error ? `${id}-error` : undefined}
              onChange={(event) => setToken(event.target.value)}
              autoFocus
            />
            {error && (
              <p id={`${id}-error`} role="alert" className="text-sm text-danger">
                {error}
              </p>
            )}
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" disabled={pending} onClick={onClose}>
              {t("cancel")}
            </Button>
            <Button type="submit" disabled={pending || !token.trim()}>
              {pending && <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" />}
              {pending ? t("saving") : t("submit")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
