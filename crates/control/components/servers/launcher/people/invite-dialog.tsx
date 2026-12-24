import { invitePlayer, type PlayerInviteView } from "@volt/api";
import { useEffect, useId, useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { CubeSpinner } from "@/components/motion/cube-loader";
import { useInviteText } from "@/components/servers/launcher/people/use-invite-text";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { NativeSelect } from "@/components/ui/native-select";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const DAYS = [1, 7, 30, 365];
const MAX_USES = 100;

interface InviteDialogProps {
  address: string;
  open: boolean;
  onClose: () => void;
  onMade: () => Promise<void>;
}

/** Makes a code, for one name or for several players, then shows the message to send. */
export function InviteDialog({ address, open, onClose, onMade }: InviteDialogProps) {
  const t = useTranslations("launcher.invite");
  const people = useTranslations("launcher.people");
  const actionMessage = useActionMessage();
  const text = useInviteText(address);
  const id = useId();
  const [name, setName] = useState("");
  const [uses, setUses] = useState("1");
  const [days, setDays] = useState("7");
  const [pending, setPending] = useState(false);
  const [failure, setFailure] = useState<unknown>();
  const [made, setMade] = useState<PlayerInviteView>();

  useEffect(() => {
    if (!open) return;
    setName("");
    setUses("1");
    setFailure(undefined);
    setMade(undefined);
  }, [open]);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setPending(true);
    setFailure(undefined);
    try {
      setMade(await invitePlayer({ name: name.trim(), uses: Number(uses) || 1, days: Number(days) }));
      void onMade();
    } catch (error) {
      setFailure(error);
    } finally {
      setPending(false);
    }
  };
  const error = failure ? (actionMessage(failure, "name") ?? actionMessage(failure)) : undefined;
  return (
    <Dialog open={open} onOpenChange={(next) => !next && !pending && onClose()}>
      <DialogContent>
        {made ? (
          <>
            <DialogHeader>
              <DialogTitle>{t("ready")}</DialogTitle>
              <DialogDescription>{t("readyText")}</DialogDescription>
            </DialogHeader>
            <div className="flex min-w-0 items-start gap-1 rounded-xl border bg-background/60 p-1 pl-4">
              <p className="min-w-0 flex-1 py-2.5 text-sm break-words whitespace-pre-line">{text(made)}</p>
              <CopyButton text={text(made)} label={t("copyMessage")} copiedLabel={people("copied")} failedLabel={people("copyFailed")} className="border-0 bg-transparent" />
            </div>
            <DialogFooter>
              <Button onClick={onClose}>{t("done")}</Button>
            </DialogFooter>
          </>
        ) : (
          <form onSubmit={submit} className="grid gap-4">
            <DialogHeader>
              <DialogTitle>{t("title")}</DialogTitle>
              <DialogDescription>{t("text")}</DialogDescription>
            </DialogHeader>
            <div className="grid gap-2">
              <Label htmlFor={`${id}-name`}>{t("name")}</Label>
              <Input
                id={`${id}-name`}
                value={name}
                onChange={(event) => setName(event.target.value)}
                maxLength={16}
                autoComplete="off"
                autoCapitalize="none"
                spellCheck={false}
                autoFocus
                aria-invalid={error ? true : undefined}
                aria-describedby={`${id}-hint`}
              />
              <p id={`${id}-hint`} role={error ? "alert" : undefined} className={error ? "text-sm text-danger" : "text-xs text-muted-foreground"}>
                {error ?? t("nameHint")}
              </p>
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div className="grid gap-2">
                <Label htmlFor={`${id}-days`}>{t("days")}</Label>
                <NativeSelect id={`${id}-days`} value={days} onChange={(event) => setDays(event.target.value)}>
                  {DAYS.map((count) => (
                    <option key={count} value={count}>
                      {t("dayCount", { count })}
                    </option>
                  ))}
                </NativeSelect>
              </div>
              {!name.trim() && (
                <div className="grid gap-2">
                  <Label htmlFor={`${id}-uses`}>{t("uses")}</Label>
                  <Input id={`${id}-uses`} type="number" inputMode="numeric" min={1} max={MAX_USES} value={uses} onChange={(event) => setUses(event.target.value)} />
                </div>
              )}
            </div>
            <DialogFooter>
              <Button type="button" variant="outline" disabled={pending} onClick={onClose}>
                {t("cancel")}
              </Button>
              <Button type="submit" disabled={pending}>
                {pending && <CubeSpinner />} {t("submit")}
              </Button>
            </DialogFooter>
          </form>
        )}
      </DialogContent>
    </Dialog>
  );
}
