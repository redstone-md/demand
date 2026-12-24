import { packSave, saveServerPack, type CaptureJob } from "@volt/api";
import { CheckCircle2, Download, Package } from "lucide-react";
import { useCallback, useEffect, useId, useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useServerText } from "@/lib/i18n/server-text";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";

const POLL_MS = 1000;
const MAX_LABEL = 60;
const running = (job?: CaptureJob | null) => job && job.state !== "done" && job.state !== "failed";

/** Saves a server with mods as a pack of the reader's own. The save goes on when the dialog closes. */
export function SavePackDialog({ serverId, serverName }: { serverId: string; serverName: string }) {
  const t = useTranslations("packs.save");
  const [open, setOpen] = useState(false);
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button size="sm" variant="outline">
          <Package /> {t("open")}
        </Button>
      </DialogTrigger>
      <DialogContent>
        <SavePack serverId={serverId} serverName={serverName} onClose={() => setOpen(false)} />
      </DialogContent>
    </Dialog>
  );
}

function SavePack({ serverId, serverName, onClose }: { serverId: string; serverName: string; onClose: () => void }) {
  const t = useTranslations("packs.save");
  const text = useServerText();
  const actionMessage = useActionMessage();
  const id = useId();
  const [name, setName] = useState(serverName.slice(0, MAX_LABEL));
  const [version, setVersion] = useState("1.0");
  const [job, setJob] = useState<CaptureJob | null>();
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string>();

  // One that runs already is picked up; one that ended before the dialog opened is not news.
  const look = useCallback(
    async (fresh: boolean) => {
      const found = await packSave({ id: serverId }).catch(() => null);
      if (found?.job && (!fresh || running(found.job))) setJob(found.job);
    },
    [serverId],
  );
  useEffect(() => void look(true), [look]);
  const busy = Boolean(running(job));
  useEffect(() => {
    if (!busy) return;
    const timer = setInterval(() => void look(false), POLL_MS);
    return () => clearInterval(timer);
  }, [busy, look]);

  const save = async (event: FormEvent) => {
    event.preventDefault();
    setSending(true);
    setError(undefined);
    setJob(null);
    try {
      await saveServerPack({ id: serverId, name, version });
      setJob({ state: "gathering", message: "", pack: null });
    } catch (failure) {
      setError(actionMessage(failure));
    } finally {
      setSending(false);
    }
  };

  const done = job?.state === "done" && job.pack;
  const problem = error ?? (job?.state === "failed" ? text(job.message) : undefined);
  return (
    <form onSubmit={save} className="grid gap-5">
      <DialogHeader>
        <DialogTitle>{t("title")}</DialogTitle>
        <DialogDescription>{t("text")}</DialogDescription>
      </DialogHeader>
      {done ? (
        <div role="status" className="grid gap-2 rounded-xl border bg-muted/30 px-4 py-3.5 text-sm">
          <p className="flex items-center gap-2 font-medium">
            <CheckCircle2 className="size-4 shrink-0 text-link" aria-hidden="true" /> {t("done", { pack: `${name} ${version}` })}
          </p>
          <p className="text-muted-foreground">{t("where")}</p>
          {job.message && <p className="text-muted-foreground">{text(job.message)}</p>}
        </div>
      ) : (
        <>
          <div className="grid gap-4 sm:grid-cols-[minmax(0,1fr)_8rem]">
            <div className="grid content-start gap-2">
              <Label htmlFor={`${id}-name`}>{t("name")}</Label>
              <Input id={`${id}-name`} value={name} onChange={(event) => setName(event.target.value)} maxLength={MAX_LABEL} required disabled={busy} />
            </div>
            <div className="grid content-start gap-2">
              <Label htmlFor={`${id}-version`}>{t("version")}</Label>
              <Input id={`${id}-version`} value={version} onChange={(event) => setVersion(event.target.value)} maxLength={MAX_LABEL} required disabled={busy} />
            </div>
          </div>
          <p className="text-sm text-muted-foreground">{t("secrets")}</p>
        </>
      )}
      {job && busy && (
        <p role="status" className="flex items-center gap-2 text-sm">
          <CubeSpinner /> {t(`stages.${job.state as "gathering"}`)}
        </p>
      )}
      {problem && (
        <p role="alert" className="text-sm text-danger">
          {problem}
        </p>
      )}
      <DialogFooter>
        {done ? (
          <>
            <Button asChild variant="outline">
              <a href={`/api/packs/${job.pack}/file`} download>
                <Download /> {t("download")}
              </a>
            </Button>
            <Button type="button" onClick={onClose}>
              {t("close")}
            </Button>
          </>
        ) : (
          <Button type="submit" disabled={busy || sending || !name.trim() || !version.trim()}>
            <Package /> {t("submit")}
          </Button>
        )}
      </DialogFooter>
    </form>
  );
}
