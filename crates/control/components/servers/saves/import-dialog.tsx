import { importSave, type SaveJob, type SaveRules } from "@volt/api";
import { useEffect, useId, useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";

import { FileDrop } from "@/components/forms/file-drop";
import { PlayNow, type PlayState } from "@/components/servers/saves/play-now";
import type { useServerUpload } from "@/components/servers/files/use-server-upload";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface ImportDialogProps {
  serverId: string;
  rules: SaveRules;
  state: PlayState;
  upload: ReturnType<typeof useServerUpload>;
  open: boolean;
  /** A file dropped on the page. */
  dropped: File | null;
  onClose: () => void;
  onStarted: (job: SaveJob) => void;
}

/** Brings a save from the reader's computer: the file, its name, and whether to play it at once. */
export function ImportDialog({ serverId, rules, state, upload, open, dropped, onClose, onStarted }: ImportDialogProps) {
  const t = useTranslations("saves.import");
  const actions = useTranslations("saves.actions");
  const actionMessage = useActionMessage();
  const nameId = useId();
  const [file, setFile] = useState<File | null>(null);
  const [name, setName] = useState("");
  const [play, setPlay] = useState(false);
  const [error, setError] = useState<string>();
  const [starting, setStarting] = useState(false);
  const ending = rules.file || "zip";
  const pending = upload.sent !== null || starting;

  const take = (next: File) => {
    const right = next.name.toLowerCase().endsWith(`.${ending}`);
    setFile(right ? next : null);
    setError(right ? undefined : rules.file ? t("wrongFile", { file: rules.file }) : t("wrong"));
  };
  useEffect(() => {
    if (!open) return;
    setFile(null);
    setName("");
    setError(undefined);
    if (dropped) take(dropped);
  }, [open, dropped]);

  const close = () => {
    upload.stop();
    onClose();
  };
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (!file || pending) return;
    setError(undefined);
    try {
      const sent = await upload.send(file);
      if (!sent) return;
      setStarting(true);
      const go = play && (!state.running || state.power);
      onStarted(await importSave({ id: serverId, upload: sent, file: file.name, name: name.trim(), play: go, restart: go && state.running }));
      onClose();
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setStarting(false);
    }
  };

  return (
    <Dialog open={open} onOpenChange={(next) => !next && close()}>
      <DialogContent>
        <form onSubmit={submit} className="grid min-w-0 gap-4">
          <DialogHeader>
            <DialogTitle>{t("title")}</DialogTitle>
            <DialogDescription>{rules.file ? t("file", { file: rules.file }) : t("text")}</DialogDescription>
          </DialogHeader>
          <FileDrop ending={ending} file={file} onPick={take} sent={upload.sent} working={starting} />
          <div className="grid gap-2">
            <Label htmlFor={nameId}>{t("name")}</Label>
            <Input id={nameId} value={name} maxLength={60} disabled={pending} placeholder={t("auto")} autoComplete="off" onChange={(event) => setName(event.target.value)} />
          </div>
          <PlayNow label={t("play")} state={state} checked={play} onChange={setPlay} />
          {error && (
            <p role="alert" className="text-sm text-danger">
              {error}
            </p>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" disabled={starting} onClick={close}>
              {upload.sent === null ? actions("cancel") : t("stop")}
            </Button>
            <Button type="submit" disabled={!file || pending}>
              {t("submit")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
