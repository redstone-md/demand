import { importSave, type SaveJob, type SaveRules } from "@volt/api";
import { FileArchive, UploadCloud } from "lucide-react";
import { useEffect, useId, useRef, useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { PlayNow, type PlayState } from "@/components/servers/saves/play-now";
import type { useSaveUpload } from "@/components/servers/saves/use-save-upload";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Progress } from "@/components/ui/progress";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

interface ImportDialogProps {
  serverId: string;
  rules: SaveRules;
  state: PlayState;
  upload: ReturnType<typeof useSaveUpload>;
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
  const picker = useRef<HTMLInputElement>(null);
  const [file, setFile] = useState<File | null>(null);
  const [name, setName] = useState("");
  const [play, setPlay] = useState(false);
  const [error, setError] = useState<string>();
  const [starting, setStarting] = useState(false);
  const ending = rules.file || "zip";
  const pending = upload.sent !== null || starting;

  const take = (next: File | undefined) => {
    if (!next) return;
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
          <input
            ref={picker}
            type="file"
            accept={`.${ending}`}
            className="hidden"
            tabIndex={-1}
            aria-hidden="true"
            onChange={(event) => {
              take(event.target.files?.[0]);
              // Reset so the same file can be picked again.
              event.target.value = "";
            }}
          />
          {file ? (
            <div className="grid min-w-0 gap-3 rounded-xl border bg-muted/30 p-4">
              <div className="flex min-w-0 items-center gap-3">
                <FileArchive className="size-5 shrink-0 text-link" aria-hidden="true" />
                <div className="min-w-0 flex-1">
                  <p className="truncate text-sm font-medium">{file.name}</p>
                  <p role="status" className="text-xs text-muted-foreground tabular-nums">
                    {upload.sent === null ? formatBytes(file.size) : t("uploading", { done: formatBytes(upload.sent), total: formatBytes(file.size) })}
                  </p>
                </div>
                {!pending && (
                  <Button type="button" size="sm" variant="ghost" onClick={() => picker.current?.click()}>
                    {t("change")}
                  </Button>
                )}
              </div>
              {pending && <Progress value={starting ? 100 : ((upload.sent ?? 0) / Math.max(file.size, 1)) * 100} aria-label={file.name} />}
            </div>
          ) : (
            <button
              type="button"
              onClick={() => picker.current?.click()}
              onDragOver={(event) => event.preventDefault()}
              onDrop={(event) => {
                event.preventDefault();
                event.stopPropagation();
                take(event.dataTransfer.files[0]);
              }}
              className="grid justify-items-center gap-1.5 rounded-xl border-2 border-dashed px-4 py-8 text-sm transition-colors outline-none hover:border-primary/60 focus-visible:ring-[3px] focus-visible:ring-ring/50"
            >
              <UploadCloud className="mb-1 size-8 text-muted-foreground" aria-hidden="true" />
              <span className="font-medium">{t("pick")}</span>
              <span className="text-muted-foreground max-lg:hidden">{t("drop")}</span>
            </button>
          )}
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
